//! Thin Tauri 2 host shell over `blog-workbench` and `blog-site`.
//!
//! All domain logic (catalogs, Markdown/wikilink/citation indexing, Typst SVG,
//! site check/build, references/Zotero, resumes, ZEN style model, live preview)
//! lives in `crates/blog-workbench`.

use blog_workbench::{
    CatalogTree, CompletionItem, DocumentAnalysis, DocumentPayload, FigureInfo, HoverInfo,
    JumpTarget, PreviewManager, PreviewStatus, ReferenceInput, ResumeDocument, ResumeExportResult,
    ResumeWorkspaceInfo, SaveResult, SiteCheckReport, SiteReferenceItem, ToolsReport,
    TypstCompileResult, Workspace, WorkspaceInfo, ZenPayload, ZenStyleModel, ZenStylePreview,
    ZoteroAnnotation, ZoteroItem, ZoteroLibraryPayload, ZoteroStatus,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};

const POLL_INTERVAL: Duration = Duration::from_millis(500);

struct StudioState {
    workspace: Arc<Mutex<Option<Workspace>>>,
    preview: Arc<Mutex<PreviewManager>>,
    watcher_stop: Mutex<Option<Arc<AtomicBool>>>,
}

impl StudioState {
    fn new() -> Self {
        Self {
            workspace: Arc::new(Mutex::new(None)),
            preview: Arc::new(Mutex::new(PreviewManager::new())),
            watcher_stop: Mutex::new(None),
        }
    }

    fn stop_watcher(&self) {
        if let Ok(mut guard) = self.watcher_stop.lock() {
            if let Some(flag) = guard.take() {
                flag.store(true, Ordering::SeqCst);
            }
        }
    }

    fn start_watcher(&self, app: AppHandle) {
        self.stop_watcher();
        let stop = Arc::new(AtomicBool::new(false));
        if let Ok(mut guard) = self.watcher_stop.lock() {
            *guard = Some(stop.clone());
        }
        let workspace = self.workspace.clone();
        std::thread::Builder::new()
            .name("studio-workspace-watcher".into())
            .spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    std::thread::sleep(POLL_INTERVAL);
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    let changes = {
                        let Ok(mut guard) = workspace.lock() else {
                            continue;
                        };
                        guard.as_mut().map(Workspace::poll_changes)
                    };
                    if let Some(changes) = changes {
                        if !changes.is_empty() {
                            let _ = app.emit("workspace-changed", changes);
                        }
                    }
                }
            })
            .ok();
    }

    fn shutdown(&self) {
        self.stop_watcher();
        if let Ok(mut preview) = self.preview.lock() {
            let _ = preview.stop();
        }
    }
}

fn err_str(err: impl std::fmt::Display) -> String {
    format!("{err:#}")
}

fn with_workspace<T, E: std::fmt::Display>(
    state: &StudioState,
    f: impl FnOnce(&mut Workspace) -> Result<T, E>,
) -> Result<T, String> {
    let mut guard = state
        .workspace
        .lock()
        .map_err(|_| "工作区锁不可用".to_string())?;
    let ws = guard
        .as_mut()
        .ok_or_else(|| "尚未打开博客工作区。".to_string())?;
    f(ws).map_err(|e| format!("{e:#}"))
}

fn workspace_paths(state: &StudioState) -> Result<(PathBuf, PathBuf, PathBuf), String> {
    let guard = state
        .workspace
        .lock()
        .map_err(|_| "工作区锁不可用".to_string())?;
    let ws = guard
        .as_ref()
        .ok_or_else(|| "尚未打开博客工作区。".to_string())?;
    Ok((
        ws.root().to_path_buf(),
        ws.site_dir().to_path_buf(),
        ws.content_root().to_path_buf(),
    ))
}

#[tauri::command]
fn get_initial_workspace_arg() -> Option<String> {
    std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .filter(|p| p.join("site").join("config.toml").is_file())
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn open_workspace(
    app: AppHandle,
    state: State<'_, StudioState>,
    root: String,
) -> Result<WorkspaceInfo, String> {
    let ws = Workspace::open(&PathBuf::from(root)).map_err(err_str)?;
    let info = ws.info().map_err(err_str)?;
    if let Ok(mut preview) = state.preview.lock() {
        let _ = preview.stop();
    }
    {
        let mut guard = state
            .workspace
            .lock()
            .map_err(|_| "工作区锁不可用".to_string())?;
        *guard = Some(ws);
    }
    state.start_watcher(app);
    Ok(info)
}

#[tauri::command]
fn init_workspace(
    app: AppHandle,
    state: State<'_, StudioState>,
    dest: String,
    name: String,
    author: String,
    url: String,
) -> Result<WorkspaceInfo, String> {
    let ws = Workspace::init_new(&PathBuf::from(dest), &name, &author, &url).map_err(err_str)?;
    let info = ws.info().map_err(err_str)?;
    if let Ok(mut preview) = state.preview.lock() {
        let _ = preview.stop();
    }
    {
        let mut guard = state
            .workspace
            .lock()
            .map_err(|_| "工作区锁不可用".to_string())?;
        *guard = Some(ws);
    }
    state.start_watcher(app);
    Ok(info)
}

#[tauri::command]
fn close_workspace(state: State<'_, StudioState>) -> Result<(), String> {
    state.shutdown();
    let mut guard = state
        .workspace
        .lock()
        .map_err(|_| "工作区锁不可用".to_string())?;
    *guard = None;
    Ok(())
}

#[tauri::command]
fn get_workspace_info(state: State<'_, StudioState>) -> Result<Option<WorkspaceInfo>, String> {
    let guard = state
        .workspace
        .lock()
        .map_err(|_| "工作区锁不可用".to_string())?;
    match guard.as_ref() {
        Some(ws) => ws.info().map(Some).map_err(err_str),
        None => Ok(None),
    }
}

#[tauri::command]
fn get_catalog(state: State<'_, StudioState>) -> Result<CatalogTree, String> {
    with_workspace(&state, |ws| ws.catalog_tree())
}

#[tauri::command]
fn create_series(
    state: State<'_, StudioState>,
    title: String,
    description: String,
) -> Result<String, String> {
    with_workspace(&state, |ws| ws.create_series(&title, &description))
}

#[tauri::command]
fn create_group(
    state: State<'_, StudioState>,
    series_id: String,
    title: String,
    description: String,
) -> Result<String, String> {
    with_workspace(&state, |ws| {
        ws.create_group(&series_id, &title, &description)
    })
}

#[tauri::command]
fn rename_container(
    state: State<'_, StudioState>,
    target_id: String,
    title: String,
    description: Option<String>,
) -> Result<(), String> {
    with_workspace(&state, |ws| {
        ws.rename_container(&target_id, &title, description.as_deref())
    })
}

#[tauri::command]
fn create_article(
    state: State<'_, StudioState>,
    title: String,
    target_id: Option<String>,
) -> Result<String, String> {
    with_workspace(&state, |ws| ws.create_article(&title, target_id.as_deref()))
}

#[tauri::command]
fn assign_article(
    state: State<'_, StudioState>,
    key: String,
    target_id: Option<String>,
    before_key: Option<Option<String>>,
    expected_revision: Option<String>,
) -> Result<(), String> {
    with_workspace(&state, |ws| {
        let before = before_key.as_ref().map(|opt| opt.as_deref());
        ws.assign_article(
            &key,
            target_id.as_deref(),
            before,
            expected_revision.as_deref(),
        )
    })
}

#[tauri::command]
fn move_article(state: State<'_, StudioState>, key: String, delta: i64) -> Result<(), String> {
    with_workspace(&state, |ws| ws.move_article(&key, delta))
}

#[tauri::command]
fn read_document(state: State<'_, StudioState>, key: String) -> Result<DocumentPayload, String> {
    with_workspace(&state, |ws| ws.read_document(&key))
}

#[tauri::command]
fn save_document(
    state: State<'_, StudioState>,
    key: String,
    content: String,
    expected_revision: Option<String>,
    force: bool,
) -> Result<SaveResult, String> {
    with_workspace(&state, |ws| {
        ws.save_document(&key, &content, expected_revision.as_deref(), force)
    })
}

#[tauri::command]
fn analyze_live(
    state: State<'_, StudioState>,
    key: String,
    content: String,
) -> Result<DocumentAnalysis, String> {
    with_workspace(&state, |ws| ws.analyze_live(&key, &content))
}

#[tauri::command]
fn completions(
    state: State<'_, StudioState>,
    key: String,
    content: String,
    cursor: usize,
) -> Result<Vec<CompletionItem>, String> {
    with_workspace(&state, |ws| ws.completions(&key, &content, cursor))
}

#[tauri::command]
fn hover(
    state: State<'_, StudioState>,
    key: String,
    content: String,
    cursor: usize,
) -> Result<Option<HoverInfo>, String> {
    with_workspace(&state, |ws| ws.hover(&key, &content, cursor))
}

#[tauri::command]
fn definition(
    state: State<'_, StudioState>,
    key: String,
    content: String,
    cursor: usize,
) -> Result<Option<JumpTarget>, String> {
    with_workspace(&state, |ws| ws.definition(&key, &content, cursor))
}

#[tauri::command]
fn get_zen_css(state: State<'_, StudioState>) -> Result<ZenPayload, String> {
    with_workspace(&state, |ws| Ok::<_, String>(ws.zen_css()))
}

#[tauri::command]
async fn start_preview(
    app: AppHandle,
    state: State<'_, StudioState>,
) -> Result<PreviewStatus, String> {
    let (root, _, _) = workspace_paths(&state)?;
    let preview = state.preview.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut manager = preview.lock().map_err(|_| "预览服务锁不可用".to_string())?;
        let emit_app = app.clone();
        manager
            .start(&root, move |event| {
                let _ = emit_app.emit("preview-event", event);
            })
            .map_err(err_str)
    })
    .await
    .map_err(|e| format!("启动预览任务失败：{e}"))?
}

#[tauri::command]
async fn stop_preview(state: State<'_, StudioState>) -> Result<PreviewStatus, String> {
    let preview = state.preview.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut manager = preview.lock().map_err(|_| "预览服务锁不可用".to_string())?;
        manager.stop().map_err(err_str)?;
        Ok(manager.status())
    })
    .await
    .map_err(|e| format!("停止预览任务失败：{e}"))?
}

#[tauri::command]
fn get_preview_status(state: State<'_, StudioState>) -> Result<PreviewStatus, String> {
    let manager = state
        .preview
        .lock()
        .map_err(|_| "预览服务锁不可用".to_string())?;
    Ok(manager.status())
}

/* =========================================================================
 * Stage 2 & 3 Commands: Figures, Site Check/Build, References/Zotero, Resume, Style
 * ========================================================================= */

#[tauri::command]
fn create_figure(
    state: State<'_, StudioState>,
    article_key: String,
    figure_id: String,
) -> Result<FigureInfo, String> {
    with_workspace(&state, |ws| ws.create_figure(&article_key, &figure_id))
}

#[tauri::command]
async fn compile_figure_svg(
    state: State<'_, StudioState>,
    typ_key: String,
) -> Result<TypstCompileResult, String> {
    let (root, _, content_root) = workspace_paths(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        blog_workbench::typst_ops::compile_figure_svg(&root, &content_root, &typ_key)
            .map_err(err_str)
    })
    .await
    .map_err(|e| format!("编译图形失败：{e}"))?
}

#[tauri::command]
async fn get_tools_report(state: State<'_, StudioState>) -> Result<ToolsReport, String> {
    let (root, _, _) = workspace_paths(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        blog_workbench::site_ops::tools_report(&root).map_err(err_str)
    })
    .await
    .map_err(|e| format!("检查工具环境失败：{e}"))?
}

#[tauri::command]
async fn run_site_check(state: State<'_, StudioState>) -> Result<SiteCheckReport, String> {
    let (root, _, _) = workspace_paths(&state)?;
    tauri::async_runtime::spawn_blocking(move || blog_workbench::site_ops::run_site_check(&root))
        .await
        .map_err(|e| format!("全站检查任务失败：{e}"))
}

#[tauri::command]
async fn run_site_build(state: State<'_, StudioState>) -> Result<u64, String> {
    let (root, _, _) = workspace_paths(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        blog_workbench::site_ops::run_site_build(&root).map_err(err_str)
    })
    .await
    .map_err(|e| format!("站点构建任务失败：{e}"))?
}

#[tauri::command]
fn list_site_references(state: State<'_, StudioState>) -> Result<Vec<SiteReferenceItem>, String> {
    with_workspace(&state, |ws| ws.list_site_references())
}

#[tauri::command]
fn upsert_site_reference(
    state: State<'_, StudioState>,
    input: ReferenceInput,
) -> Result<String, String> {
    with_workspace(&state, |ws| ws.upsert_site_reference(&input))
}

#[tauri::command]
fn delete_site_reference(state: State<'_, StudioState>, citekey: String) -> Result<bool, String> {
    with_workspace(&state, |ws| ws.delete_site_reference(&citekey))
}

#[tauri::command]
async fn zotero_status(port: u16) -> Result<ZoteroStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        blog_workbench::references_store::zotero_status(port)
    })
    .await
    .map_err(|e| format!("检查 Zotero 状态失败：{e}"))
}

#[tauri::command]
async fn zotero_fetch_library(
    state: State<'_, StudioState>,
    port: u16,
    library_path: String,
    query: String,
) -> Result<ZoteroLibraryPayload, String> {
    let (_, site_dir, _) = workspace_paths(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        blog_workbench::references_store::zotero_fetch_library(
            &site_dir,
            port,
            &library_path,
            &query,
        )
        .map_err(err_str)
    })
    .await
    .map_err(|e| format!("读取 Zotero 文献失败：{e}"))?
}

#[tauri::command]
async fn zotero_fetch_annotations(
    port: u16,
    library_path: String,
    item_key: String,
) -> Result<Vec<ZoteroAnnotation>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        blog_workbench::references_store::zotero_fetch_annotations(port, &library_path, &item_key)
            .map_err(err_str)
    })
    .await
    .map_err(|e| format!("读取 Zotero 批注失败：{e}"))?
}

#[tauri::command]
fn zotero_export_item(state: State<'_, StudioState>, item: ZoteroItem) -> Result<String, String> {
    with_workspace(&state, |ws| ws.zotero_export_item(&item))
}

#[tauri::command]
fn zotero_create_reading_note(
    state: State<'_, StudioState>,
    item: ZoteroItem,
    annotations: Vec<ZoteroAnnotation>,
    target_id: Option<String>,
) -> Result<String, String> {
    with_workspace(&state, |ws| {
        ws.zotero_create_reading_note(&item, &annotations, target_id.as_deref())
    })
}

#[tauri::command]
fn get_resume_info(state: State<'_, StudioState>) -> Result<ResumeWorkspaceInfo, String> {
    with_workspace(&state, |ws| ws.resume_info())
}

#[tauri::command]
fn read_resume(state: State<'_, StudioState>, name: String) -> Result<ResumeDocument, String> {
    with_workspace(&state, |ws| ws.read_resume(&name))
}

#[tauri::command]
fn save_resume(
    state: State<'_, StudioState>,
    name: String,
    content: String,
    expected_revision: Option<String>,
    force: bool,
) -> Result<SaveResult, String> {
    with_workspace(&state, |ws| {
        ws.save_resume(&name, &content, expected_revision.as_deref(), force)
    })
}

#[tauri::command]
async fn compile_resume_svg(
    state: State<'_, StudioState>,
    name: String,
    include_private: bool,
) -> Result<TypstCompileResult, String> {
    let (root, _, _) = workspace_paths(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        blog_workbench::resume::compile_resume_svg(&root, &name, include_private).map_err(err_str)
    })
    .await
    .map_err(|e| format!("编译简历 SVG 失败：{e}"))?
}

#[tauri::command]
async fn export_resume_pdf(
    state: State<'_, StudioState>,
    name: String,
    include_private: bool,
) -> Result<ResumeExportResult, String> {
    let (root, _, _) = workspace_paths(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        blog_workbench::resume::export_resume_pdf(&root, &name, include_private).map_err(err_str)
    })
    .await
    .map_err(|e| format!("导出简历 PDF 失败：{e}"))?
}

#[tauri::command]
fn read_zen_model(state: State<'_, StudioState>) -> Result<ZenStyleModel, String> {
    with_workspace(&state, |ws| ws.read_zen_model())
}

#[tauri::command]
fn preview_zen_model(
    state: State<'_, StudioState>,
    model: ZenStyleModel,
) -> Result<ZenStylePreview, String> {
    with_workspace(&state, |ws| Ok::<_, String>(ws.preview_zen_model(&model)))
}

#[tauri::command]
fn save_zen_model(
    state: State<'_, StudioState>,
    model: ZenStyleModel,
) -> Result<ZenStylePreview, String> {
    with_workspace(&state, |ws| ws.save_zen_model(&model))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(StudioState::new())
        .invoke_handler(tauri::generate_handler![
            get_initial_workspace_arg,
            open_workspace,
            init_workspace,
            close_workspace,
            get_workspace_info,
            get_catalog,
            create_series,
            create_group,
            rename_container,
            create_article,
            assign_article,
            move_article,
            read_document,
            save_document,
            analyze_live,
            completions,
            hover,
            definition,
            get_zen_css,
            start_preview,
            stop_preview,
            get_preview_status,
            create_figure,
            compile_figure_svg,
            get_tools_report,
            run_site_check,
            run_site_build,
            list_site_references,
            upsert_site_reference,
            delete_site_reference,
            zotero_status,
            zotero_fetch_library,
            zotero_fetch_annotations,
            zotero_export_item,
            zotero_create_reading_note,
            get_resume_info,
            read_resume,
            save_resume,
            compile_resume_svg,
            export_resume_pdf,
            read_zen_model,
            preview_zen_model,
            save_zen_model,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Research Blog Studio");

    app.run(|app_handle, event| {
        if matches!(event, RunEvent::Exit) {
            if let Some(state) = app_handle.try_state::<StudioState>() {
                state.shutdown();
            }
        }
    });
}

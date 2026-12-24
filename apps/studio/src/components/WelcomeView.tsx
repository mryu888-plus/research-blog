import React, { useState } from "react";
import { api } from "../api";
import type { WorkspaceInfo } from "../types";
import {
  AppBar,
  BrandMark,
  Button,
  DropdownMenu,
  EditorialList,
  EditorialRow,
  Field,
  IconButton,
  IconFolder,
  IconGrid,
  IconMoon,
  IconMore,
  IconPlus,
  IconSun,
  Input,
  SectionHeading,
  useContextMenu,
} from "../zen-ui";

interface WelcomeViewProps {
  recentRoots: string[];
  theme: "dark" | "light";
  onToggleTheme: () => void;
  onOpenShowcase: () => void;
  onRemoveRecent: (root: string) => void;
  onOpened: (info: WorkspaceInfo) => void;
}

export function WelcomeView({
  recentRoots,
  theme,
  onToggleTheme,
  onOpenShowcase,
  onRemoveRecent,
  onOpened,
}: WelcomeViewProps) {
  const ctx = useContextMenu();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [showInit, setShowInit] = useState(false);
  const [initDest, setInitDest] = useState("");
  const [initName, setInitName] = useState("我的研究手记");
  const [initAuthor, setInitAuthor] = useState("Researcher");
  const [initUrl, setInitUrl] = useState("https://example.invalid/notes/");

  const openPath = async (root: string) => {
    setBusy(true);
    setError(null);
    try {
      const info = await api.openWorkspace(root);
      onOpened(info);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handlePickExisting = async () => {
    const dir = await api.pickDirectory("选择 Research Blog 博客目录");
    if (dir) {
      await openPath(dir);
    }
  };

  const handlePickInitDir = async () => {
    const dir = await api.pickDirectory("选择新建博客的目标空目录");
    if (dir) {
      setInitDest(dir);
    }
  };

  const handleInitSubmit = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!initDest.trim()) {
      setError("请先填写或选择一个目标目录（须不存在或为空）。");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const info = await api.initWorkspace({
        dest: initDest.trim(),
        name: initName.trim(),
        author: initAuthor.trim(),
        url: initUrl.trim(),
      });
      onOpened(info);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="welcome-screen">
      <AppBar
        left={<BrandMark name="Research Studio" />}
        right={
          <DropdownMenu
            align="end"
            items={[
              {
                id: "theme",
                label: theme === "dark" ? "浅色主题" : "深色主题",
                icon: theme === "dark" ? <IconSun size={14} /> : <IconMoon size={14} />,
                onSelect: onToggleTheme,
              },
              {
                id: "showcase",
                label: "ZEN UI 组件标本",
                icon: <IconGrid size={14} />,
                onSelect: onOpenShowcase,
              },
            ]}
            trigger={({ open, toggle }) => (
              <IconButton active={open} onClick={toggle} title="更多" aria-label="更多">
                <IconMore size={16} />
              </IconButton>
            )}
          />
        }
      />

      <main className="welcome-body">
        <div className="welcome-container">
          <section className="welcome-hero">
            <h1 className="welcome-title">Research Studio</h1>
            <p className="welcome-sub">个人风格、博客与简历工作台。</p>
            <div className="welcome-actions">
              <Button variant="ink" size="lg" disabled={busy} onClick={handlePickExisting}>
                <IconFolder size={15} />
                <span>打开博客目录</span>
              </Button>
              <Button
                variant="ghost"
                size="lg"
                disabled={busy}
                onClick={() => {
                  setShowInit((v) => !v);
                  setError(null);
                }}
              >
                <IconPlus size={15} />
                <span>{showInit ? "收起" : "新建站点"}</span>
              </Button>
            </div>
            {error && (
              <div className="zen-field-error" role="alert" style={{ marginTop: 14 }}>
                {error}
              </div>
            )}
          </section>

          {showInit && (
            <form className="welcome-init-card" onSubmit={handleInitSubmit}>
              <h2 className="zen-dialog-title">初始化新站点</h2>
              <Field label="目标目录" htmlFor="init-dest" hint="须不存在或为空">
                <div className="welcome-init-row">
                  <Input
                    id="init-dest"
                    mono
                    value={initDest}
                    onChange={(e) => setInitDest(e.target.value)}
                    placeholder="例如：C:\Users\name\my-notes"
                  />
                  <Button variant="ghost" onClick={handlePickInitDir}>
                    浏览
                  </Button>
                </div>
              </Field>
              <Field label="站点名称" htmlFor="init-name">
                <Input
                  id="init-name"
                  value={initName}
                  onChange={(e) => setInitName(e.target.value)}
                />
              </Field>
              <Field label="作者名称" htmlFor="init-author">
                <Input
                  id="init-author"
                  value={initAuthor}
                  onChange={(e) => setInitAuthor(e.target.value)}
                />
              </Field>
              <Field label="站点地址" hint="base_url" htmlFor="init-url">
                <Input
                  id="init-url"
                  mono
                  value={initUrl}
                  onChange={(e) => setInitUrl(e.target.value)}
                />
              </Field>
              <div className="zen-dialog-footer">
                <Button variant="ghost" onClick={() => setShowInit(false)}>
                  取消
                </Button>
                <Button type="submit" variant="ink" disabled={busy}>
                  {busy ? "创建中…" : "创建并打开"}
                </Button>
              </div>
            </form>
          )}

          {recentRoots.length > 0 && (
            <section aria-label="最近打开的博客">
              <SectionHeading title="最近打开" />
              <EditorialList>
                {recentRoots.map((root) => {
                  const name = root.split(/[\\/]/).filter(Boolean).pop() || root;
                  return (
                    <EditorialRow
                      key={root}
                      title={name}
                      meta={root}
                      disabled={busy}
                      onClick={() => openPath(root)}
                      onContextMenu={(e) => {
                        ctx.open(e, [
                          {
                            id: "open",
                            label: "打开工作区",
                            icon: <IconFolder size={13} />,
                            onSelect: () => void openPath(root),
                          },
                          {
                            id: "copy",
                            label: "复制路径",
                            onSelect: () => void navigator.clipboard?.writeText(root).catch(() => {}),
                          },
                          {
                            id: "remove",
                            label: "从最近列表移除",
                            danger: true,
                            separatorBefore: true,
                            onSelect: () => onRemoveRecent(root),
                          },
                        ]);
                      }}
                    />
                  );
                })}
              </EditorialList>
            </section>
          )}
        </div>
      </main>
    </div>
  );
}

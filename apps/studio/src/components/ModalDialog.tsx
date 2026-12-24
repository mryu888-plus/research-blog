import React, { useEffect, useMemo, useRef, useState } from "react";
import type { ArticleSummary, CatalogTree } from "../types";
import { Button, Dialog, Field, Input, Select, type SelectOption } from "../zen-ui";

export type ModalSpec =
  | { kind: "new-series" }
  | { kind: "new-group"; seriesId: string; seriesTitle: string }
  | {
      kind: "rename-container";
      targetId: string;
      currentTitle: string;
      currentDescription: string;
      containerLabel: "系列" | "分组";
    }
  | { kind: "new-article"; targetId: string | null; targetLabel: string }
  | { kind: "assign-article"; article: ArticleSummary }
  | { kind: "new-figure"; articleKey: string; articleTitle: string };

interface ModalDialogProps {
  spec: ModalSpec | null;
  catalog: CatalogTree | null;
  onClose: () => void;
  onCreateSeries: (title: string, description: string) => Promise<void>;
  onCreateGroup: (seriesId: string, title: string, description: string) => Promise<void>;
  onRenameContainer: (targetId: string, title: string, description: string) => Promise<void>;
  onCreateArticle: (title: string, targetId: string | null) => Promise<void>;
  onAssignArticle: (key: string, targetId: string | null) => Promise<void>;
  onCreateFigure: (articleKey: string, figureId: string, caption: string) => Promise<void>;
}

export function ModalDialog({
  spec,
  catalog,
  onClose,
  onCreateSeries,
  onCreateGroup,
  onRenameContainer,
  onCreateArticle,
  onAssignArticle,
  onCreateFigure,
}: ModalDialogProps) {
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [selectedTarget, setSelectedTarget] = useState<string>("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    setError(null);
    setBusy(false);
    if (spec?.kind === "rename-container") {
      setTitle(spec.currentTitle);
      setDescription(spec.currentDescription);
    } else {
      setTitle("");
      setDescription("");
    }
    if (spec?.kind === "new-article") {
      setSelectedTarget(spec.targetId ?? "");
    } else if (spec?.kind === "assign-article") {
      setSelectedTarget("");
    }
    if (spec) {
      setTimeout(() => {
        inputRef.current?.focus();
        if (spec.kind === "rename-container") inputRef.current?.select();
      }, 0);
    }
  }, [spec]);

  const destinationOptions: SelectOption<string>[] = useMemo(
    () => [
      { value: "", label: "未归类" },
      ...(catalog?.series.flatMap((s) => [
        {
          value: s.id,
          label: s.title,
          meta: `${s.articles.length} 篇`,
        },
        ...s.groups.map((g) => ({
          value: g.id,
          label: `${s.title} / ${g.title}`,
          meta: `${g.articles.length} 篇`,
        })),
      ]) ?? []),
    ],
    [catalog]
  );

  if (!spec) return null;

  const modalTitle =
    spec.kind === "new-series"
      ? "新建系列"
      : spec.kind === "new-group"
        ? `在「${spec.seriesTitle}」中新建分组`
        : spec.kind === "rename-container"
          ? `重命名${spec.containerLabel}`
          : spec.kind === "new-article"
            ? "新建文章"
            : spec.kind === "new-figure"
              ? `为「${spec.articleTitle}」新建图形`
              : `移动「${spec.article.title}」`;

  const handleSubmit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      if (spec.kind === "new-series") {
        await onCreateSeries(title, description);
      } else if (spec.kind === "new-group") {
        await onCreateGroup(spec.seriesId, title, description);
      } else if (spec.kind === "rename-container") {
        await onRenameContainer(spec.targetId, title, description);
      } else if (spec.kind === "new-article") {
        await onCreateArticle(title, selectedTarget || null);
      } else if (spec.kind === "assign-article") {
        await onAssignArticle(spec.article.key, selectedTarget || null);
      } else if (spec.kind === "new-figure") {
        await onCreateFigure(spec.articleKey, title, description);
      }
      onClose();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      open
      onClose={onClose}
      closeOnBackdrop={!busy}
      closeOnEscape={!busy}
      title={modalTitle}
      asForm
      onSubmit={handleSubmit}
      footer={
        <>
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            取消
          </Button>
          <Button type="submit" variant="ink" disabled={busy}>
            {busy ? "处理中…" : "确认"}
          </Button>
        </>
      }
    >
      {spec.kind !== "assign-article" && (
        <Field
          label={spec.kind === "new-figure" ? "图形 ID" : "标题"}
          htmlFor="modal-title-input"
        >
          <Input
            ref={inputRef}
            id="modal-title-input"
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder={
              spec.kind === "new-article"
                ? "例如：注意力机制推导"
                : spec.kind === "new-figure"
                  ? "例如：attention-flow"
                  : "输入名称"
            }
            required
          />
        </Field>
      )}

      {(spec.kind === "new-series" ||
        spec.kind === "new-group" ||
        spec.kind === "rename-container" ||
        spec.kind === "new-figure") && (
        <Field
          label={spec.kind === "new-figure" ? "图标题" : "简介"}
          htmlFor="modal-desc-input"
          hint="可选"
        >
          <Input
            id="modal-desc-input"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder={spec.kind === "new-figure" ? "图注说明文字" : "一句话说明用途"}
          />
        </Field>
      )}

      {(spec.kind === "new-article" || spec.kind === "assign-article") && (
        <Field label="所属系列或分组" htmlFor="modal-target-select">
          <Select
            id="modal-target-select"
            value={selectedTarget}
            options={destinationOptions}
            onChange={setSelectedTarget}
          />
        </Field>
      )}

      {error && (
        <div className="zen-field-error" role="alert">
          {error}
        </div>
      )}
    </Dialog>
  );
}

import { useMemo } from "react";
import type { ArticleSummary, ResumeFileInfo } from "../types";
import {
  CommandPalette,
  IconBook,
  IconDocument,
  IconGrid,
  IconPalette,
  type CommandPaletteItem,
} from "../zen-ui";

interface QuickOpenModalProps {
  open: boolean;
  articles: ArticleSummary[];
  resumeFiles: ResumeFileInfo[];
  onClose: () => void;
  onSelectArticle: (key: string) => void;
  onSelectResume: (name: string) => void;
  onOpenReferences: () => void;
  onOpenStyle: () => void;
  onOpenShowcase?: () => void;
}

const RESUME_PREFIX = "__resume__:";
const CMD_REFERENCES = "__cmd__:references";
const CMD_STYLE = "__cmd__:style";
const CMD_SHOWCASE = "__cmd__:showcase";

export function QuickOpenModal({
  open,
  articles,
  resumeFiles,
  onClose,
  onSelectArticle,
  onSelectResume,
  onOpenReferences,
  onOpenStyle,
  onOpenShowcase,
}: QuickOpenModalProps) {
  const items = useMemo<CommandPaletteItem[]>(() => {
    const list: CommandPaletteItem[] = articles.map((a) => ({
      id: a.key,
      group: "文章",
      title: a.title,
      subtitle: a.slug,
      draft: a.draft,
      keywords: [...a.tags, ...a.aliases],
    }));

    for (const file of resumeFiles) {
      list.push({
        id: `${RESUME_PREFIX}${file.name}`,
        group: "简历",
        title: file.name,
        subtitle: "profile",
        icon: <IconDocument size={14} />,
        keywords: ["cv", "resume", "profile", "简历"],
      });
    }

    list.push(
      {
        id: CMD_REFERENCES,
        group: "工具与设置",
        title: "文献库",
        subtitle: "书目与 Zotero",
        shortcut: "Ctrl Shift R",
        icon: <IconBook size={14} />,
        keywords: ["refs", "references", "zotero", "citation", "文献", "书目", "引用"],
      },
      {
        id: CMD_STYLE,
        group: "工具与设置",
        title: "风格与主题",
        subtitle: "ZEN.md",
        icon: <IconPalette size={14} />,
        keywords: ["zen", "style", "theme", "tokens", "风格", "配色", "主题"],
      },
      {
        id: "ZEN.md",
        group: "工具与设置",
        title: "ZEN.md",
        subtitle: "风格源码",
        icon: <IconPalette size={14} />,
        keywords: ["zen", "source", "源码"],
      }
    );

    if (onOpenShowcase) {
      list.push({
        id: CMD_SHOWCASE,
        group: "工具与设置",
        title: "组件标本",
        subtitle: "ZEN UI",
        icon: <IconGrid size={14} />,
        keywords: ["zen-ui", "showcase", "components", "标本", "组件"],
      });
    }

    return list;
  }, [articles, resumeFiles, onOpenShowcase]);

  return (
    <CommandPalette
      open={open}
      onClose={onClose}
      items={items}
      placeholder="跳转文章、简历或设置…"
      emptyText="没有匹配的项目"
      ariaLabel="快速跳转"
      onSelect={(id) => {
        if (id === CMD_SHOWCASE) {
          onOpenShowcase?.();
        } else if (id === CMD_REFERENCES) {
          onOpenReferences();
        } else if (id === CMD_STYLE) {
          onOpenStyle();
        } else if (id.startsWith(RESUME_PREFIX)) {
          onSelectResume(id.slice(RESUME_PREFIX.length));
        } else {
          onSelectArticle(id);
        }
      }}
    />
  );
}

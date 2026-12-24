import type { SVGProps } from "react";

export type IconProps = SVGProps<SVGSVGElement> & { size?: number };

function Svg({ size = 16, children, ...props }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.5}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      {...props}
    >
      {children}
    </svg>
  );
}

export const IconSidebar = (p: IconProps) => (
  <Svg {...p}>
    <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
    <path d="M9.5 4.5v15" />
  </Svg>
);

export const IconSplit = (p: IconProps) => (
  <Svg {...p}>
    <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
    <path d="M14.5 4.5v15" />
  </Svg>
);

export const IconSearch = (p: IconProps) => (
  <Svg {...p}>
    <circle cx="10.8" cy="10.8" r="6.8" />
    <path d="m16 16 4.5 4.5" />
  </Svg>
);

export const IconSun = (p: IconProps) => (
  <Svg {...p}>
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4" />
  </Svg>
);

export const IconMoon = (p: IconProps) => (
  <Svg {...p}>
    <path d="M20.4 13.3A8.5 8.5 0 0 1 10.7 3.6a8.6 8.6 0 1 0 9.7 9.7Z" />
  </Svg>
);

export const IconPlus = (p: IconProps) => (
  <Svg {...p}>
    <path d="M12 5v14M5 12h14" />
  </Svg>
);

export const IconClose = (p: IconProps) => (
  <Svg {...p}>
    <path d="M6 6 18 18M18 6 6 18" />
  </Svg>
);

export const IconCheck = (p: IconProps) => (
  <Svg {...p}>
    <path d="m5 12.5 4.5 4.5L19 7.5" />
  </Svg>
);

export const IconFolder = (p: IconProps) => (
  <Svg {...p}>
    <path d="M3.5 7.5a2 2 0 0 1 2-2h4.2l2 2h6.8a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-9Z" />
  </Svg>
);

export const IconFolderPlus = (p: IconProps) => (
  <Svg {...p}>
    <path d="M3.5 7.5a2 2 0 0 1 2-2h4.2l2 2h6.8a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-9Z" />
    <path d="M12 10.5v5M9.5 13h5" />
  </Svg>
);

export const IconRefresh = (p: IconProps) => (
  <Svg {...p}>
    <path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3" />
    <path d="M19.5 4.5v3.8h-3.8" />
  </Svg>
);

export const IconExternal = (p: IconProps) => (
  <Svg {...p}>
    <path d="M7 17 17 7M9.5 7H17v7.5" />
  </Svg>
);

export const IconArrowLeft = (p: IconProps) => (
  <Svg {...p}>
    <path d="M18 12H6M11 7l-5 5 5 5" />
  </Svg>
);

export const IconChevronRight = (p: IconProps) => (
  <Svg {...p}>
    <path d="m9.5 6.5 5.5 5.5-5.5 5.5" />
  </Svg>
);

export const IconChevronDown = (p: IconProps) => (
  <Svg {...p}>
    <path d="m6.5 9.5 5.5 5.5 5.5-5.5" />
  </Svg>
);

export const IconArrowUp = (p: IconProps) => (
  <Svg {...p}>
    <path d="M12 18V6M7 11l5-5 5 5" />
  </Svg>
);

export const IconArrowDown = (p: IconProps) => (
  <Svg {...p}>
    <path d="M12 6v12M7 13l5 5 5-5" />
  </Svg>
);

export const IconMove = (p: IconProps) => (
  <Svg {...p}>
    <path d="M4.5 7.5h15M4.5 12h10M4.5 16.5h15" />
    <path d="m17 10 2.5 2-2.5 2" />
  </Svg>
);

export const IconSave = (p: IconProps) => (
  <Svg {...p}>
    <path d="M5 4.5h11.5L19.5 7.5V19a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1V5.5a1 1 0 0 1 1-1Z" />
    <path d="M8.5 4.5v5h7v-5M8.5 19.5v-5.5h7v5.5" />
  </Svg>
);

export const IconPlay = (p: IconProps) => (
  <Svg {...p}>
    <path d="m8 5.5 10.5 6.5L8 18.5V5.5Z" />
  </Svg>
);

export const IconStop = (p: IconProps) => (
  <Svg {...p}>
    <rect x="6.5" y="6.5" width="11" height="11" rx="1.5" />
  </Svg>
);

export const IconPalette = (p: IconProps) => (
  <Svg {...p}>
    <path d="M12 3.5a8.5 8.5 0 1 0 0 17h1.4a2.1 2.1 0 0 0 1.6-3.5 1.8 1.8 0 0 1 1.4-3h1.6a2.5 2.5 0 0 0 2.5-2.5A8 8 0 0 0 12 3.5Z" />
    <circle cx="8" cy="10.5" r="1" fill="currentColor" stroke="none" />
    <circle cx="11.5" cy="7.5" r="1" fill="currentColor" stroke="none" />
    <circle cx="15.5" cy="9.5" r="1" fill="currentColor" stroke="none" />
    <circle cx="8.5" cy="14.5" r="1" fill="currentColor" stroke="none" />
  </Svg>
);

export const IconHash = (p: IconProps) => (
  <Svg {...p}>
    <path d="M9.5 4.5 7.5 19.5M16.5 4.5l-2 15M4.5 9.5h15M3.5 14.5h15" />
  </Svg>
);

export const IconDocument = (p: IconProps) => (
  <Svg {...p}>
    <path d="M6.5 3.5h7.5L18.5 8v12.5h-12V3.5Z" />
    <path d="M13.5 3.5V8.5h5M9.5 12.5h5M9.5 16h3.5" />
  </Svg>
);

export const IconBook = (p: IconProps) => (
  <Svg {...p}>
    <path d="M4.5 5.5A2.5 2.5 0 0 1 7 3h12.5v16.5H7a2.5 2.5 0 0 0-2.5 2V5.5Z" />
    <path d="M4.5 19.5A2.5 2.5 0 0 1 7 17h12.5" />
  </Svg>
);

export const IconSpark = (p: IconProps) => (
  <Svg {...p}>
    <path d="M12 3.5 13.8 9.2 19.5 11l-5.7 1.8L12 18.5l-1.8-5.7L4.5 11l5.7-1.8L12 3.5Z" />
  </Svg>
);

export const IconGrid = (p: IconProps) => (
  <Svg {...p}>
    <rect x="4" y="4" width="6.5" height="6.5" rx="1" />
    <rect x="13.5" y="4" width="6.5" height="6.5" rx="1" />
    <rect x="4" y="13.5" width="6.5" height="6.5" rx="1" />
    <rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1" />
  </Svg>
);

export const IconMore = (p: IconProps) => (
  <Svg {...p}>
    <circle cx="6.5" cy="12" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="17.5" cy="12" r="1.2" fill="currentColor" stroke="none" />
  </Svg>
);

export const IconSettings = (p: IconProps) => (
  <Svg {...p}>
    <path d="M4.5 7h4.5M14 7h5.5M4.5 12h9.5M19 12h.5M4.5 17h2.5M12 17h7.5" />
    <circle cx="11.5" cy="7" r="2.2" />
    <circle cx="16.5" cy="12" r="2.2" />
    <circle cx="9.5" cy="17" r="2.2" />
  </Svg>
);

export const ZEN_ICON_CATALOG = [
  ["Sidebar", IconSidebar],
  ["Split", IconSplit],
  ["Search", IconSearch],
  ["Sun", IconSun],
  ["Moon", IconMoon],
  ["Plus", IconPlus],
  ["Close", IconClose],
  ["Check", IconCheck],
  ["Folder", IconFolder],
  ["FolderPlus", IconFolderPlus],
  ["Refresh", IconRefresh],
  ["External", IconExternal],
  ["ArrowLeft", IconArrowLeft],
  ["ChevronRight", IconChevronRight],
  ["ChevronDown", IconChevronDown],
  ["ArrowUp", IconArrowUp],
  ["ArrowDown", IconArrowDown],
  ["Move", IconMove],
  ["Save", IconSave],
  ["Play", IconPlay],
  ["Stop", IconStop],
  ["Palette", IconPalette],
  ["Hash", IconHash],
  ["Document", IconDocument],
  ["Book", IconBook],
  ["Spark", IconSpark],
  ["Grid", IconGrid],
  ["More", IconMore],
  ["Settings", IconSettings],
] as const;

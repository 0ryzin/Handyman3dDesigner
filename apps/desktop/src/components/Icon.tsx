const paths: Record<string, string> = {
  projects: "M4 5h7v6H4zM13 5h7v4h-7zM13 11h7v8h-7zM4 13h7v6H4z",
  customers: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zm-7 8a7 7 0 0 1 14 0",
  catalogue: "M4 6h16M4 12h16M4 18h10",
  shop: "M4 8h16l-1.5 11h-13zM8 8V6a4 4 0 0 1 8 0v2",
  about: "M12 8h.01M11 12h1v5h1M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z",
  business: "M4 21V8l8-5 8 5v13M9 21v-6h6v6M4 21h16",
  settings: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
  plus: "M12 5v14M5 12h14",
  search: "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zm9 3-4.3-4.3",
  back: "M15 18l-6-6 6-6",
  close: "M6 6l12 12M18 6 6 18",
  kitchen: "M4 10h16v10H4zM4 10V6h16v4M9 14h6",
  bathroom: "M3 12h18v3a5 5 0 0 1-5 5H8a5 5 0 0 1-5-5zM6 12V6a2 2 0 0 1 4 0",
  bedroom: "M3 18v-6h18v6M3 12V7h8v5M3 18v2M21 18v2",
  utility: "M5 3h14v18H5zM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM8 6h.01",
  other: "M4 4h16v16H4zM4 12h16M12 4v16",
  more: "M12 5h.01M12 12h.01M12 19h.01",
  trash: "M4 7h16M10 11v6M14 11v6M6 7l1 12h10l1-12M9 7V4h6v3",
  open: "M5 12h14M13 6l6 6-6 6",
  image: "M4 5h16v14H4zM4 16l4-4 3 3 4-5 5 6M9 9h.01",
  upload: "M12 16V4M7 9l5-5 5 5M4 20h16",
  edit: "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
  link: "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
  cart: "M3 4h2l2.5 11h10L20 7H6M9 20h.01M17 20h.01",
  box: "M21 8 12 3 3 8v8l9 5 9-5zM3 8l9 5 9-5M12 13v8",
  undo: "M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3",
  redo: "M15 14l5-5-5-5M20 9H10a6 6 0 0 0 0 12h3",
  check: "M5 12l4 4 10-10",
  fit: "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5",
  top: "M12 3v10M8 9l4 4 4-4M4 17l8 4 8-4-8-4z",
  turnLeft: "M4 12a8 8 0 1 0 2.3-5.7M4 4v4h4",
  turnRight: "M20 12a8 8 0 1 1-2.3-5.7M20 4v4h-4",
  design: "M3 9l9-6 9 6v11H3zM9 20v-6h6v6",
};

export function Icon({ name, size = 20, stroke = 1.8 }: { name: string; size?: number; stroke?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor"
      strokeWidth={stroke} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={paths[name] ?? paths.box} />
    </svg>
  );
}

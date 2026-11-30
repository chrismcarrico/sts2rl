/**
 * Small line icons for intents and room types, drawn in `currentColor` on a 16×16 grid so they
 * follow the text colour in both themes. `<Icon>` is an inline icon for HTML; `<IconAt>` places
 * one inside an SVG (the map).
 */

const S = { fill: "none", stroke: "currentColor", strokeWidth: 1.5, strokeLinecap: "round", strokeLinejoin: "round" } as const;
const F = { fill: "currentColor", stroke: "none" } as const;

const sword = (
  <>
    <path {...S} d="M3 13 L11 5 M11 5 L13 3 L13.5 2.5 L13 5 L11 5 M5 9 L7 11 M3 13 L2.5 13.5" />
  </>
);

const SHAPES: Record<string, React.ReactNode> = {
  // ---- intents
  attack: sword,
  death_blow: (
    <>
      {sword}
      <circle {...F} cx="12.5" cy="12.5" r="2" />
    </>
  ),
  defend: <path {...S} d="M8 2 L13 4 V8 C13 11 10.5 13 8 14 C5.5 13 3 11 3 8 V4 Z" />,
  buff: <path {...S} d="M8 13 V3 M4 7 L8 3 L12 7" />,
  debuff: <path {...S} d="M8 3 V13 M4 9 L8 13 L12 9" />,
  status: (
    <>
      <rect {...S} x="4" y="2.5" width="8" height="11" rx="1.5" />
      <path {...S} d="M6.5 6 L9.5 9 M9.5 6 L6.5 9" />
    </>
  ),
  card_debuff: (
    <>
      <rect {...S} x="4" y="2.5" width="8" height="11" rx="1.5" />
      <path {...S} d="M8 5.5 V9.5 M6.5 8 L8 9.5 L9.5 8" />
    </>
  ),
  summon: (
    <>
      <circle {...S} cx="6" cy="6" r="2.2" />
      <path {...S} d="M2.5 13 C2.5 10.5 4 9.5 6 9.5 C8 9.5 9.5 10.5 9.5 13 M12.5 6 V11 M10 8.5 H15" />
    </>
  ),
  stun: <path {...S} d="M8 2 L9.3 6.2 L13.7 6.2 L10.2 8.8 L11.5 13 L8 10.4 L4.5 13 L5.8 8.8 L2.3 6.2 L6.7 6.2 Z" />,
  sleep: <path {...S} d="M4 4 H8 L4 9 H8 M9.5 8 H12.5 L9.5 12 H12.5" />,
  heal: <path {...S} d="M8 3.5 V12.5 M3.5 8 H12.5" />,
  escape: <path {...S} d="M6 3 H3 V13 H6 M9 5 L12 8 L9 11 M12 8 H6" />,
  unknown: (
    <>
      <path {...S} d="M5.5 6 C5.5 4.3 6.6 3.2 8 3.2 C9.4 3.2 10.5 4.2 10.5 5.6 C10.5 7.4 8 7.6 8 9.6" />
      <circle {...F} cx="8" cy="12.3" r="1" />
    </>
  ),
  // ---- rooms
  Monster: (
    <>
      <path {...S} d="M3.5 8 C3.5 4.5 5.5 3 8 3 C10.5 3 12.5 4.5 12.5 8 V13 L10.5 11.5 L8 13 L5.5 11.5 L3.5 13 Z" />
      <circle {...F} cx="6.3" cy="7" r="0.9" />
      <circle {...F} cx="9.7" cy="7" r="0.9" />
    </>
  ),
  Elite: (
    <>
      <path {...S} d="M3.5 9 C3.5 6 5.5 4.5 8 4.5 C10.5 4.5 12.5 6 12.5 9 V13.5 H3.5 Z M3.5 6 L2.5 2.5 L5.5 4.8 M12.5 6 L13.5 2.5 L10.5 4.8" />
      <circle {...F} cx="6.3" cy="8.5" r="0.9" />
      <circle {...F} cx="9.7" cy="8.5" r="0.9" />
    </>
  ),
  Boss: (
    <>
      <path {...S} d="M3 12.5 H13 L13.5 5 L10.5 8 L8 3 L5.5 8 L2.5 5 Z" />
    </>
  ),
  RestSite: <path {...S} d="M8 2.5 C10 5 11.5 6.5 11.5 9 C11.5 11.2 10 13 8 13 C6 13 4.5 11.2 4.5 9 C4.5 7.5 5.3 6.5 6 6 C6 7.5 6.8 8.3 7.5 8.3 C7.5 6 7 4.5 8 2.5 Z M3 14 H13" />,
  Shop: (
    <>
      <path {...S} d="M3.5 6 H12.5 L11.8 13.5 H4.2 Z M6 6 V4.5 C6 3.4 6.9 2.5 8 2.5 C9.1 2.5 10 3.4 10 4.5 V6" />
    </>
  ),
  Treasure: (
    <>
      <path {...S} d="M2.5 7 H13.5 V13 H2.5 Z M2.5 7 C2.5 4.5 4 3.5 8 3.5 C12 3.5 13.5 4.5 13.5 7 M8 7 V9.5" />
    </>
  ),
  Event: (
    <>
      <path {...S} d="M5.5 6 C5.5 4.3 6.6 3.2 8 3.2 C9.4 3.2 10.5 4.2 10.5 5.6 C10.5 7.4 8 7.6 8 9.6" />
      <circle {...F} cx="8" cy="12.3" r="1" />
    </>
  ),
  Ancient: (
    <>
      <path {...S} d="M8 2.5 L13 5.5 V10.5 L8 13.5 L3 10.5 V5.5 Z" />
      <circle {...S} cx="8" cy="8" r="2" />
    </>
  ),
};
SHAPES.Unknown = SHAPES.Event;

export function hasIcon(name: string): boolean {
  return name in SHAPES;
}

/** An inline icon (1em square by default). `title` makes it announced; without one it is decorative. */
export function Icon({ name, size = "1em", title, className }: { name: string; size?: number | string; title?: string; className?: string }) {
  const shape = SHAPES[name];
  if (!shape) return null;
  return (
    <svg
      className={`icon${className ? ` ${className}` : ""}`}
      viewBox="0 0 16 16"
      width={size}
      height={size}
      role={title ? "img" : undefined}
      aria-label={title}
      aria-hidden={title ? undefined : true}
    >
      {title && <title>{title}</title>}
      {shape}
    </svg>
  );
}

/** An icon centred on (`x`, `y`) inside an SVG. */
export function IconAt({ name, x, y, size }: { name: string; x: number; y: number; size: number }) {
  const shape = SHAPES[name];
  if (!shape) return null;
  return (
    <svg x={x - size / 2} y={y - size / 2} width={size} height={size} viewBox="0 0 16 16" aria-hidden>
      {shape}
    </svg>
  );
}

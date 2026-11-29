// Elementos de marca de OrbitQuest, redibujados en SVG a partir de
// "C · Pin de misión": el pin con el planeta y su punto azul en órbita,
// y la estela de puntos del banner.

const VIOLET = '#7552cc';
const BLUE = '#037ef3';
const WHITE = '#ffffff';

/** Pin de misión. `tone="violet"`: pin violeta y planeta blanco; `"white"`: al revés. */
export function PinLogo({ size = 40, tone = 'violet' }: { size?: number; tone?: 'violet' | 'white' }) {
  const pin = tone === 'violet' ? VIOLET : WHITE;
  const ink = tone === 'violet' ? WHITE : VIOLET;
  const id = `pin-front-${tone}`;
  return (
    <svg width={size} height={size * (76 / 64)} viewBox="0 0 64 76" aria-hidden="true">
      <defs>
        <clipPath id={id}>
          <rect x="0" y="31" width="64" height="45" />
        </clipPath>
      </defs>
      <path d="M32 74C22 64 4 50 4 30a28 28 0 0 1 56 0c0 20-18 34-28 44Z" fill={pin} />
      <g fill="none" stroke={ink} strokeWidth="3.4" strokeLinecap="round">
        <ellipse cx="32" cy="31" rx="19" ry="6.5" transform="rotate(-14 32 31)" />
        <circle cx="30" cy="30" r="9" fill={pin} />
        <ellipse cx="32" cy="31" rx="19" ry="6.5" transform="rotate(-14 32 31)" clipPath={`url(#${id})`} />
      </g>
      <circle cx="49.4" cy="24.9" r="4.4" fill={BLUE} stroke={pin} strokeWidth="2" />
    </svg>
  );
}

/** Logotipo: pin + "OrbitQuest". */
export function Wordmark({ size = 22 }: { size?: number }) {
  return (
    <span style={{ display: 'inline-flex', alignItems: 'center', gap: size * 0.4 }}>
      <PinLogo size={size * 1.3} />
      <span style={{ fontWeight: 800, fontSize: size, letterSpacing: '-0.03em' }}>OrbitQuest</span>
    </span>
  );
}

/** Órbita decorativa para las tarjetas oscuras: planeta violeta, núcleo azul y trayectorias. */
export function Orbit({ size = 220, style }: { size?: number; style?: React.CSSProperties }) {
  return (
    <svg className="oq-orbit" width={size} height={size} viewBox="0 0 220 220" aria-hidden="true" style={style}>
      <circle cx="110" cy="110" r="150" fill="none" stroke="rgb(255 255 255 / 0.10)" strokeWidth="1.5" />
      <circle cx="110" cy="110" r="74" fill={VIOLET} />
      <circle cx="122" cy="98" r="40" fill={BLUE} />
    </svg>
  );
}

/** Estela de puntos con el punto azul, como en el banner. */
export function Trail({ width = 220, light = false }: { width?: number; light?: boolean }) {
  const dots = light ? 'rgb(255 255 255 / 0.45)' : '#c1b1e8';
  return (
    <svg width={width} height={width * (60 / 220)} viewBox="0 0 220 60" aria-hidden="true">
      <path
        d="M8 44C30 6 70 10 100 28s62 22 86 2 30-18 30-18"
        fill="none"
        stroke={dots}
        strokeWidth="3.5"
        strokeLinecap="round"
        strokeDasharray="0.1 11"
      />
      <circle cx="8" cy="44" r="5" fill={dots} />
      <circle cx="160" cy="36" r="7" fill={BLUE} stroke={WHITE} strokeWidth="2.5" />
    </svg>
  );
}

// Datos de prueba del prototipo (OrbitQuest app mobile/OrbitQuest App.dc.html).
// Más adelante vienen del backend; por ahora todo es local.

export type BrandKey = 'ct' | 'cs' | 'up';
export type MissionType = 'presencia' | 'redes' | 'encuesta';

export type Mission = {
  id: string;
  brand: string;
  key: BrandKey;
  type: MissionType;
  kicker: string;
  title: string;
  sub: string;
  reward: number;
  canje?: string;
  canjeSub?: string;
  steps: string[];
  /** Puntos que la marca ya entregó / presupuesto total de la misión. */
  delivered?: number;
  budget?: number;
  tags: string[];
  near?: boolean;
  soon?: boolean;
  caption?: string;
  stationPlace?: string;
};

export const MISSIONS: Record<string, Mission> = {
  ruta: {
    id: 'ruta', brand: 'Café Tropical', key: 'ct', type: 'presencia', kicker: 'Presencia',
    title: 'Ruta del café', sub: 'Acerca tu celular en 3 estaciones', reward: 120,
    canje: '1 latte', canjeSub: 'en cualquier local',
    steps: ['Estación 1 · Equipetrol', 'Estación 2 · Plaza principal', 'Estación 3 · Ventura Mall'],
    delivered: 5200, budget: 12000, tags: ['A 1,2 km', 'Hasta el 15 dic'], near: true,
    stationPlace: 'Ventura Mall',
  },
  noche: {
    id: 'noche', brand: 'Cervecería Sur', key: 'cs', type: 'redes', kicker: 'Redes',
    title: 'Tu noche en Sur', sub: 'Publica una foto con #NocheSur', reward: 80,
    canje: '2×1 en pintas', canjeSub: 'jueves y viernes',
    steps: ['Toma una foto en el local', 'Publícala con #NocheSur', 'Confirma aquí tu publicación'],
    delivered: 3120, budget: 8000, tags: ['400 m', 'Quedan 46 cupos'], near: true,
    caption: 'Mi noche en @cerveceriasur #NocheSur',
  },
  trivia: {
    id: 'trivia', brand: 'Bebidas Andinas', key: 'cs', type: 'encuesta', kicker: 'Encuesta',
    title: 'Trivia de lanzamiento', sub: '5 preguntas', reward: 40, steps: [],
    tags: ['Próximamente'], soon: true,
  },
};

export const MISSION_IDS = Object.keys(MISSIONS);

export const BRANDS: Record<BrandKey, { name: string; initials: string; about: string }> = {
  ct: { name: 'Café Tropical', initials: 'CT', about: 'Cafeterías · recorre sus estaciones y gana cafés' },
  cs: { name: 'Cervecería Sur', initials: 'CS', about: 'Cervecería · noches, fotos y 2×1' },
  up: { name: 'Comunidad UPDS', initials: 'UP', about: 'Universidad · eventos, ferias y actividades' },
};

export const BRAND_KEYS = Object.keys(BRANDS) as BrandKey[];

export type Reward = { id: string; key: BrandKey; title: string; sub: string; cost: number };

export const REWARDS: Reward[] = [
  { id: 'latte', key: 'ct', title: 'Latte o capuchino', sub: 'En cualquier local', cost: 300 },
  { id: 'postre', key: 'ct', title: 'Postre del día', sub: 'Con cualquier bebida', cost: 180 },
  { id: 'pinta', key: 'cs', title: '2×1 en pintas', sub: 'Jueves y viernes', cost: 400 },
  { id: 'vaso', key: 'cs', title: 'Vaso edición Sur', sub: 'Retiro en barra', cost: 650 },
  { id: 'feria', key: 'up', title: 'Entrada Feria de Innovación', sub: 'Campus UPDS · 6 dic', cost: 200 },
];

/** Comprobaciones que se muestran al verificar una misión. */
export const CHECKS: Record<'presencia' | 'redes', string[]> = {
  presencia: [
    'Toque verificado por la estación',
    'Dentro de la zona de Ventura Mall',
    'Primera visita a esta estación',
    'Registrado en tu pasaporte',
  ],
  redes: [
    'Publicación con #NocheSur encontrada',
    'Cuenta vinculada a tu pasaporte',
    'Pública y de las últimas 24 h',
    'Registrado en tu pasaporte',
  ],
};

/** 1240 → "1.240" (separador de miles boliviano). */
export const fmtN = (n: number) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, '.');

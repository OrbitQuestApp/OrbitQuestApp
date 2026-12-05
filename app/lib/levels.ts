// Niveles del pasaporte, calculados a partir del XP (= puntos ganados con misiones).
// Compartido entre el servidor y la app.
const LEVELS = [
  { min: 0, name: 'Novato' },
  { min: 100, name: 'Explorador' },
  { min: 300, name: 'Aventurero' },
  { min: 700, name: 'Navegante' },
  { min: 1500, name: 'Leyenda' },
];

export function levelFor(xp: number) {
  let i = 0;
  while (i + 1 < LEVELS.length && xp >= LEVELS[i + 1].min) i++;
  const next = LEVELS[i + 1];
  return {
    level: i + 1,
    name: LEVELS[i].name,
    xp,
    /** XP del nivel actual y del siguiente (null si es el último). */
    from: LEVELS[i].min,
    to: next?.min ?? null,
    progress: next ? (xp - LEVELS[i].min) / (next.min - LEVELS[i].min) : 1,
  };
}

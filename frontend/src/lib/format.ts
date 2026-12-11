import type { Habitat } from "../types/api";

const HABITATS: Record<Habitat, string> = { forest: "Forêt", park: "Parc", garden: "Jardin" };

export function habitatLabel(habitat: Habitat): string {
  return HABITATS[habitat] ?? habitat;
}

/** « 11 déc., 06:30 » */
export function formatDateTime(iso: string): string {
  return new Date(iso).toLocaleString("fr-FR", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
}

/** « 11 déc. » */
export function formatDay(day: string): string {
  return new Date(`${day}T12:00:00`).toLocaleDateString("fr-FR", { day: "numeric", month: "short" });
}

/**
 * Temps écoulé depuis une date, en français : « il y a 5 min », « il y a 3 h », « il y a 2 jours ».
 */
export function timeAgo(iso: string | null, now: Date = new Date()): string {
  if (!iso) return "jamais";
  // TODO: À implémenter par le développeur (RAM-002) — remplacer cet affichage brut par le format décrit ci-dessus
  void now;
  return formatDateTime(iso);
}

export function formatHz(hz: number): string {
  return hz >= 1000 ? `${(hz / 1000).toFixed(1).replace(".", ",")} kHz` : `${Math.round(hz)} Hz`;
}

export function formatIndex(value: number | null, digits = 0): string {
  return value === null ? "—" : value.toFixed(digits).replace(".", ",");
}

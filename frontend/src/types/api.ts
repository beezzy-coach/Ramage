/** Types des réponses de l'API (voir wiki, page « Architecture »). */

export type Habitat = "forest" | "park" | "garden";

export interface Sensor {
  id: number;
  name: string;
  habitat: Habitat;
  latitude: number;
  longitude: number;
  installedAt: string;
  lastRecordingAt: string | null;
  aci24h: number | null;
}

export interface DailyIndices {
  day: string; // AAAA-MM-JJ
  recordings: number;
  aciAvg: number | null;
  ndsiAvg: number | null;
  events: number | null;
}

export interface Recording {
  id: number;
  sensorId: number;
  recordedAt: string;
  durationS: number;
  aci: number;
  ndsi: number | null;
  bi: number | null;
  eventCount: number;
  hasAudio: boolean;
}

export interface SoundEvent {
  startS: number;
  endS: number;
  peakHz: number;
}

export interface RecordingDetail extends Recording {
  events: SoundEvent[];
}

export interface SpectrogramImage {
  width: number;
  height: number;
  maxHz: number;
  durationS: number;
  pixels: number[];
}

import type { DailyIndices, Recording, RecordingDetail, Sensor, SpectrogramImage } from "../types/api";
import { mockDaily, mockRecordingDetail, mockRecordings, mockSensors, mockSpectrogram } from "./mockData";

export const API_URL = import.meta.env.VITE_API_URL ?? "http://localhost:8000";

/** Version de démonstration en ligne (GitHub Pages) : pas d'API, uniquement des données factices. */
export const DEMO = import.meta.env.VITE_DEMO === "true";

export interface ApiResult<T> {
  data: T;
  /** true si l'API n'a pas répondu et que l'on affiche des données factices */
  mock: boolean;
}

async function get<T>(path: string): Promise<T> {
  if (DEMO) throw new Error("Version de démonstration : pas d'API");
  const res = await fetch(`${API_URL}${path}`);
  if (!res.ok) throw new Error(`${res.status} ${res.statusText}`);
  return res.json() as Promise<T>;
}

/** Appelle l'API ; en cas d'échec réseau, renvoie les données factices pour pouvoir travailler sur l'UI seule. */
async function withFallback<T>(path: string, fallback: () => T): Promise<ApiResult<T>> {
  try {
    return { data: await get<T>(path), mock: false };
  } catch {
    return { data: fallback(), mock: true };
  }
}

export const api = {
  sensors: () => withFallback<Sensor[]>("/api/sensors", () => mockSensors),
  sensor: (id: number) =>
    withFallback<Sensor>(`/api/sensors/${id}`, () => mockSensors.find((s) => s.id === id) ?? mockSensors[0]),
  daily: (id: number, days = 14) => withFallback<DailyIndices[]>(`/api/sensors/${id}/daily?days=${days}`, () => mockDaily(id, days)),
  recordings: (sensorId: number, limit = 20) =>
    withFallback<Recording[]>(`/api/recordings?sensor_id=${sensorId}&limit=${limit}`, () => mockRecordings(sensorId, limit)),
  recording: (id: number) => withFallback<RecordingDetail>(`/api/recordings/${id}`, () => mockRecordingDetail(id)),
  spectrogram: (id: number, width: number, height: number) =>
    withFallback<SpectrogramImage>(`/api/recordings/${id}/spectrogram?width=${width}&height=${height}`, () =>
      mockSpectrogram(id, width, height),
    ),
  audioUrl: (id: number) => `${API_URL}/api/recordings/${id}/audio`,
};

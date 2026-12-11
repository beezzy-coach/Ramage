/** Données factices, utilisées quand l'API ne répond pas et pour la démo en ligne. */
import type { DailyIndices, Recording, RecordingDetail, Sensor, SpectrogramImage } from "../types/api";

const now = Date.now();
const hour = 3_600_000;

export const mockSensors: Sensor[] = [
  { id: 1, name: "Bois de la Ramée", habitat: "forest", latitude: 43.6107, longitude: 1.3537, installedAt: new Date(now - 14 * 24 * hour).toISOString(), lastRecordingAt: new Date(now - 0.5 * hour).toISOString(), aci24h: 1890 },
  { id: 2, name: "Parc des Tilleuls", habitat: "park", latitude: 43.6047, longitude: 1.4442, installedAt: new Date(now - 14 * 24 * hour).toISOString(), lastRecordingAt: new Date(now - 1.2 * hour).toISOString(), aci24h: 1610 },
  { id: 3, name: "Jardin partagé des Lilas", habitat: "garden", latitude: 43.5872, longitude: 1.4561, installedAt: new Date(now - 14 * 24 * hour).toISOString(), lastRecordingAt: new Date(now - 26 * hour).toISOString(), aci24h: null },
  { id: 4, name: "Coteau des Chênes", habitat: "forest", latitude: 43.5538, longitude: 1.4985, installedAt: new Date(now - 14 * 24 * hour).toISOString(), lastRecordingAt: new Date(now - 0.8 * hour).toISOString(), aci24h: 1925 },
  { id: 5, name: "Square du Moulin", habitat: "park", latitude: 43.6235, longitude: 1.4207, installedAt: new Date(now - 14 * 24 * hour).toISOString(), lastRecordingAt: new Date(now - 2 * hour).toISOString(), aci24h: 1580 },
];

export function mockDaily(sensorId: number, days: number): DailyIndices[] {
  return Array.from({ length: days }, (_, i) => {
    const date = new Date(now - (days - 1 - i) * 24 * hour);
    const wave = Math.sin((i + sensorId) / 2.5);
    return {
      day: date.toISOString().slice(0, 10),
      recordings: 12,
      aciAvg: 1700 + 150 * wave + sensorId * 20,
      ndsiAvg: null,
      events: Math.round(180 + 60 * wave),
    };
  });
}

export function mockRecordings(sensorId: number, limit: number): Recording[] {
  return Array.from({ length: limit }, (_, i) => ({
    id: sensorId * 1000 + i,
    sensorId,
    recordedAt: new Date(now - i * 2 * hour).toISOString(),
    durationS: 30,
    aci: 1600 + ((i * 37) % 400),
    ndsi: null,
    bi: null,
    eventCount: (i * 7) % 30,
    hasAudio: i < 12,
  }));
}

export function mockRecordingDetail(id: number): RecordingDetail {
  const base = mockRecordings(Math.floor(id / 1000) || 1, 1)[0];
  return {
    ...base,
    id,
    events: [
      { startS: 2.1, endS: 2.6, peakHz: 4200 },
      { startS: 7.4, endS: 8.3, peakHz: 5600 },
      { startS: 15.0, endS: 15.4, peakHz: 3100 },
    ],
  };
}

/** Spectrogramme factice : bruit de fond et quelques « chants » en diagonale. */
export function mockSpectrogram(_id: number, width: number, height: number): SpectrogramImage {
  const pixels: number[] = [];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const noise = 40 + ((x * 13 + y * 7) % 23);
      const song = [0.1, 0.3, 0.55, 0.8].some((s) => {
        const cx = s * width;
        const cy = height * (0.35 + 0.2 * Math.sin(s * 9)) - (x - cx) * 0.3;
        return x > cx && x < cx + width * 0.04 && Math.abs(y - cy) < 2;
      });
      pixels.push(song ? 230 : y > height * 0.9 ? 120 : noise);
    }
  }
  return { width, height, maxHz: 8000, durationS: 30, pixels };
}

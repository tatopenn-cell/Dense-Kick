export function cn(...inputs: (string | undefined | null | false)[]): string {
  return inputs.filter(Boolean).join(' ');
}

export function formatFrequency(hz: number): string {
  if (hz >= 1000) {
    return (hz / 1000).toFixed(1) + ' kHz';
  }
  return hz + ' Hz';
}

export function formatTime(ms: number): string {
  if (ms >= 1000) {
    return (ms / 1000).toFixed(2) + ' s';
  }
  return ms + ' ms';
}

export function dbToLinear(db: number): number {
  return Math.pow(10, db / 20);
}

export function linearToDb(linear: number): number {
  return 20 * Math.log10(Math.max(linear, 1e-10));
}

export function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}

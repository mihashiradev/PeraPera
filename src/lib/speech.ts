/** Loudness that looks like speech, for the overlay preview. */
export function speechLevel(ms: number): number {
  const syllable = Math.abs(Math.sin(ms / 95));
  const phrase = 0.65 + 0.35 * Math.sin(ms / 610);
  const gap = ms % 300 > 250 ? 0.3 : 1;
  return Math.max(0.06, syllable * phrase * gap);
}

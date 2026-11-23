const STOPS = [0.32, 0.56, 0.9];
const MAX = 0.94;

function sheetStop(fraction, velocity) {
  const fling = 0.5;
  if (velocity > fling) {
    return [...STOPS].reverse().find((stop) => stop < fraction - 0.02) ?? null;
  }
  if (velocity < -fling) {
    return STOPS.find((stop) => stop > fraction + 0.02) ?? MAX;
  }
  if (fraction < 0.12) return null;
  return STOPS.find((stop) => Math.abs(stop - fraction) <= 0.05) ?? fraction;
}

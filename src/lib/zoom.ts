import type { Size } from "../services/backend";

export const MIN_SCALE = 0.02;
export const MAX_SCALE = 32;

/**
 * The scale at which a picture fits inside `box`, never above its real size.
 * A quarter turn swaps its sides.
 */
export function fitScale(box: Size, picture: Size, quarterTurns: number): number {
  const sideways = Math.abs(quarterTurns % 2) === 1;
  const width = sideways ? picture.height : picture.width;
  const height = sideways ? picture.width : picture.height;
  if (box.width <= 0 || box.height <= 0 || width <= 0 || height <= 0) return 1;
  return Math.min(box.width / width, box.height / height, 1);
}

export function clampScale(scale: number): number {
  return Math.min(Math.max(scale, MIN_SCALE), MAX_SCALE);
}

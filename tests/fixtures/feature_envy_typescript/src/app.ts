import { Shape, Box } from "./shape";
export function area(s: Shape) { return s.a * s.b + s.c * s.d; }
export function vol(b: Box) { return b.w * b.h * b.l * b.m; }

/** How large a visualizer should draw. A canvas outside the page keeps the size
 *  it was given and shows the whole window in small. */
export function measure(canvas: HTMLCanvasElement) {
  if (!canvas.isConnected) return { width: canvas.width, height: canvas.height, scale: canvas.width / 620 };
  const scale = Math.min(1.5, devicePixelRatio);
  return {
    width: Math.max(1, Math.round(canvas.clientWidth * scale)),
    height: Math.max(1, Math.round(canvas.clientHeight * scale)),
    scale
  };
}

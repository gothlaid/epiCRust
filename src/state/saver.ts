/**
 * Delays saving until changes pause, so dragging a slider or typing CSS does
 * not write to disk on every event. Unsaved changes are written when the page
 * is hidden or closed.
 */
export function createSaver<T>(
  save: (value: T) => Promise<void>,
  onError: (error: unknown) => void,
) {
  let pending: { value: T } | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const flush = () => {
    clearTimeout(timer);
    if (!pending) return;
    const { value } = pending;
    pending = null;
    save(value).catch(onError);
  };

  window.addEventListener("pagehide", flush);
  document.addEventListener("visibilitychange", flush);

  return (value: T) => {
    pending = { value };
    clearTimeout(timer);
    timer = setTimeout(flush, 300);
  };
}

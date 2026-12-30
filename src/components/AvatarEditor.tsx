import { useEffect, useRef, useState } from "react";
import { useText } from "../state/settings";
import { Button, Slider } from "./ui";

const SIZE = 256;
const MAX_ZOOM = 400;
const KEY_STEP = 8;

const moves: Record<string, [number, number]> = {
  ArrowLeft: [-KEY_STEP, 0],
  ArrowRight: [KEY_STEP, 0],
  ArrowUp: [0, -KEY_STEP],
  ArrowDown: [0, KEY_STEP],
};

/** Crops a picture to a square: drag or use the arrow keys to move it. */
export function AvatarEditor({
  image,
  onDone,
  onCancel,
}: {
  image: ImageBitmap;
  onDone(dataUrl: string): void;
  onCancel(): void;
}) {
  const t = useText();
  const canvas = useRef<HTMLCanvasElement>(null);
  const [zoom, setZoom] = useState(100);
  // Distance of the picture's centre from the centre of the canvas.
  const [offset, setOffset] = useState({ x: 0, y: 0 });

  const scale = (Math.max(SIZE / image.width, SIZE / image.height) * zoom) / 100;
  const width = image.width * scale;
  const height = image.height * scale;

  // The picture always covers the whole canvas.
  const clamp = (value: number, length: number) => {
    const limit = (length - SIZE) / 2;
    return Math.min(limit, Math.max(-limit, value));
  };
  const x = clamp(offset.x, width);
  const y = clamp(offset.y, height);
  const moveBy = (dx: number, dy: number) => setOffset({ x: x + dx, y: y + dy });

  useEffect(() => {
    const context = canvas.current?.getContext("2d");
    if (!context) return;
    context.imageSmoothingQuality = "high";
    context.clearRect(0, 0, SIZE, SIZE);
    context.drawImage(image, (SIZE - width) / 2 + x, (SIZE - height) / 2 + y, width, height);
  }, [image, width, height, x, y]);

  return (
    <div className="flex flex-col items-center gap-5">
      <canvas
        ref={canvas}
        width={SIZE}
        height={SIZE}
        tabIndex={0}
        role="img"
        aria-label={t.avatarFrame}
        className="size-56 cursor-grab touch-none rounded-full active:cursor-grabbing"
        onPointerDown={(event) => event.currentTarget.setPointerCapture(event.pointerId)}
        onPointerMove={(event) => {
          if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
          const ratio = SIZE / event.currentTarget.clientWidth;
          moveBy(event.movementX * ratio, event.movementY * ratio);
        }}
        onKeyDown={(event) => {
          const move = moves[event.key];
          if (!move) return;
          event.preventDefault();
          moveBy(...move);
        }}
      />
      <div className="w-full">
        <Slider label={t.zoom} min={100} max={MAX_ZOOM} value={zoom} unit="%" onChange={setZoom} />
      </div>
      <div className="flex w-full gap-2">
        <Button className="flex-1" onClick={onCancel}>
          {t.back}
        </Button>
        <Button
          variant="primary"
          className="flex-1"
          onClick={() => canvas.current && onDone(canvas.current.toDataURL("image/png"))}
        >
          {t.done}
        </Button>
      </div>
    </div>
  );
}

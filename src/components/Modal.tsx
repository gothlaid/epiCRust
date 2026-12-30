import { X } from "lucide-react";
import { useEffect, useRef, type ReactNode } from "react";
import { useText } from "../state/settings";

export function Modal({
  side = false,
  labelledBy,
  className = "",
  onClose,
  children,
}: {
  /** Attached to the right edge instead of the centre. */
  side?: boolean;
  labelledBy: string;
  className?: string;
  onClose(): void;
  children: ReactNode;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const t = useText();

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => element?.close();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-labelledby={labelledBy}
      onCancel={(event) => {
        // File inputs inside the dialog also send a cancel event.
        if (event.target !== event.currentTarget) return;
        event.preventDefault();
        onClose();
      }}
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
      className={`glass modal ${side ? "modal-side" : "modal-center"} overflow-hidden rounded-panel text-fg ${className}`}
    >
      <div className="h-full overflow-y-auto">{children}</div>
      <button
        type="button"
        aria-label={t.close}
        onClick={onClose}
        className="glass absolute top-3 right-3 rounded-full p-2.5"
      >
        <X size={18} aria-hidden />
      </button>
    </dialog>
  );
}

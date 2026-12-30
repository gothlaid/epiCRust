import { useState } from "react";
import { isHex } from "../theme/colors";

export function ColorField({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange(value: string): void;
}) {
  // Holds the text while it is not a complete colour yet.
  const [draft, setDraft] = useState<string | null>(null);

  return (
    <div className="flex items-center gap-3 text-sm">
      <input
        type="color"
        aria-label={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="field size-10 p-1"
      />
      <label>
        <span className="block">{label}</span>
        <input
          type="text"
          value={draft ?? value}
          maxLength={7}
          spellCheck={false}
          aria-invalid={draft !== null}
          onChange={(event) => {
            const text = event.target.value;
            setDraft(isHex(text) ? null : text);
            if (isHex(text)) onChange(text.toLowerCase());
          }}
          onBlur={() => setDraft(null)}
          className="w-20 bg-transparent text-muted tabular-nums select-text"
        />
      </label>
    </div>
  );
}

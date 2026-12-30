import type { ComponentProps, ReactNode } from "react";

const buttonStyles = {
  primary: "bg-accent text-on-accent enabled:hover:bg-accent-hover",
  secondary: "glass-flat relative text-fg enabled:hover:bg-elevated",
};

export function Button({
  variant = "secondary",
  className = "",
  ...props
}: ComponentProps<"button"> & { variant?: keyof typeof buttonStyles }) {
  return (
    <button
      type="button"
      className={`inline-flex items-center justify-center gap-2 rounded-control px-4 py-2 text-sm font-semibold transition enabled:active:scale-97 ${buttonStyles[variant]} ${className}`}
      {...props}
    />
  );
}

export function PageTitle({ children }: { children: ReactNode }) {
  return <h1 className="text-2xl font-bold">{children}</h1>;
}

export function Section({
  title,
  hint,
  children,
}: {
  title: string;
  hint?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className="ec-section glass-flat relative rounded-panel p-6">
      <h2 className="text-base font-semibold">{title}</h2>
      {hint && <p className="mt-1 max-w-prose text-sm text-muted">{hint}</p>}
      <div className="mt-4">{children}</div>
    </section>
  );
}

export function ProgressBar({ value, label }: { value: number; label: string }) {
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.floor(value * 100)}
      className="h-1.5 overflow-hidden rounded-control bg-line"
    >
      <div
        className="h-full origin-left bg-accent transition-transform duration-500 ease-linear"
        style={{ transform: `scaleX(${value})` }}
      />
    </div>
  );
}

export function Slider({
  label,
  value,
  min = 0,
  max,
  unit,
  onChange,
}: {
  label: string;
  value: number;
  min?: number;
  max: number;
  unit: string;
  onChange(value: number): void;
}) {
  return (
    <label className="block text-sm">
      <span className="flex justify-between">
        {label}
        <span className="text-muted tabular-nums">
          {value}
          {unit}
        </span>
      </span>
      <input
        type="range"
        min={min}
        max={max}
        value={value}
        onChange={(event) => onChange(event.target.valueAsNumber)}
        className="mt-2 w-full"
      />
    </label>
  );
}

export function Select<T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: Record<T, string>;
  onChange(value: T): void;
}) {
  return (
    <label className="flex items-center gap-2 text-sm">
      <span className="text-muted">{label}</span>
      <select
        value={value}
        onChange={(event) => onChange(event.target.value as T)}
        className="field px-3 py-2"
      >
        {(Object.entries(options) as [T, string][]).map(([key, text]) => (
          <option key={key} value={key}>
            {text}
          </option>
        ))}
      </select>
    </label>
  );
}

export function Switch({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange(checked: boolean): void;
}) {
  return (
    <label className="flex items-center justify-between gap-4 text-sm">
      {label}
      <input
        type="checkbox"
        role="switch"
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
        className="switch"
      />
    </label>
  );
}

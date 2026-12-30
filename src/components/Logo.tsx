// Degrees; the tooth at 108 is left out, where the letter is open.
const TEETH = [0, 36, 72, 144, 180, 216, 252, 288, 324];

// The cut at the open end continues the side of the tooth next to it.
const LETTER =
  "M82.72 57.5Q85.72 57.5 86.22 54.5A36.5 36.5 0 1 0 76.72 74.87L69.38 64.76Q67.61 62.33 65.73 64.66A21.5 21.5 0 0 1 29.85 57.5Z" +
  "M29.85 42.5A21.5 21.5 0 0 1 70.15 42.5Z";

/** A gear that reads as the letter “e”. The same drawing is in public/icon.svg. */
export function Logo({ className = "" }: { className?: string }) {
  return (
    <svg viewBox="0 0 100 100" aria-hidden className={`text-accent ${className}`}>
      <g fill="currentColor">
        {TEETH.map((angle) => (
          <rect
            key={angle}
            x="43"
            y="5"
            width="14"
            height="12"
            rx="3"
            transform={`rotate(${angle} 50 50)`}
          />
        ))}
      </g>
      <path d={LETTER} fill="currentColor" fillRule="evenodd" />
    </svg>
  );
}

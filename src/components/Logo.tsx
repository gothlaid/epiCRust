// Degrees; the tooth at 108 is left out, where the letter is open.
const TEETH = [0, 36, 72, 144, 180, 216, 252, 288, 324];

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
      <path
        d="M21 50H79A29 29 0 1 0 72.2 68.6"
        fill="none"
        stroke="currentColor"
        strokeWidth="15"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function Glyph({
  button,
}: {
  button: "cross" | "circle" | "ps" | "l1" | "r1" | "options";
}) {
  if (button === "options")
    return (
      <span className="glyph options" aria-label="Options button">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path
            d="M6 7h12M6 12h12M6 17h12"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            strokeLinecap="round"
          />
        </svg>
      </span>
    );
  if (button === "ps")
    return (
      <span className="glyph ps" aria-label="PS button">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path
            d="M8 16V4h5c4 0 5 5 1 7M8 18c-6-1-6-3-1-4m5 5c9-2 10-5 3-5l-3 1"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            strokeLinecap="round"
          />
        </svg>
      </span>
    );
  return (
    <span
      className={`glyph ${button}`}
      aria-label={
        button === "cross"
          ? "X"
          : button === "circle"
            ? "Circle"
            : button.toUpperCase()
      }
    >
      {button === "cross"
        ? "×"
        : button === "circle"
          ? "○"
          : button.toUpperCase()}
    </span>
  );
}

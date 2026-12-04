type Props = {
  className?: string;
  title?: string;
  "aria-label": string;
  disabled?: boolean;
  onClick: () => void;
};

export function IconDelete({
  className,
  title,
  disabled,
  onClick,
  "aria-label": ariaLabel,
}: Props) {
  return (
    <button
      type="button"
      className={`icon-delete${className ? ` ${className}` : ""}`}
      title={title}
      aria-label={ariaLabel}
      disabled={disabled}
      onClick={(event) => {
        event.stopPropagation();
        onClick();
      }}
    >
      <svg viewBox="0 0 12 12" aria-hidden="true">
        <path d="M3 3l6 6M9 3L3 9" />
      </svg>
    </button>
  );
}

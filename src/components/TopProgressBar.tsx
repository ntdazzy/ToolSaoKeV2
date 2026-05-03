/**
 * Indeterminate top progress bar — dùng khi đang chuyển tab/filter.
 * Render với position absolute, parent cần `relative`.
 */
export function TopProgressBar() {
  return (
    <div className="absolute top-0 left-0 right-0 h-0.5 overflow-hidden bg-bg-subtle z-10">
      <div className="top-progress" />
    </div>
  );
}

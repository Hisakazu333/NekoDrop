import { useState, type UIEvent } from "react";

export function useScrollFade() {
  const [progress, setProgress] = useState(0);
  return {
    progress,
    onScroll: (event: UIEvent<HTMLElement>) =>
      setProgress(Math.min(1, Math.max(0, event.currentTarget.scrollTop) / 24))
  };
}

export function ScrollFade({ progress }: { progress: number }) {
  return <div aria-hidden className="nd-scroll-fade" style={{ opacity: progress }} />;
}

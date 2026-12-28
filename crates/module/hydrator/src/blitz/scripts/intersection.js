(() => {
  if (typeof globalThis.IntersectionObserver !== "undefined") return;

  const observers = new Set();

  new MutationObserver(() =>
    observers.forEach((observer) => observer.evaluate()),
  ).observe(document, {
    subtree: true,
    childList: true,
  });

  globalThis.IntersectionObserver = class IntersectionObserver {
    constructor(
      callback,
      { root = null, rootMargin = "0px", threshold = 0 } = {},
    ) {
      this.root = root;
      this.rootMargin = rootMargin;
      this.thresholds = [].concat(threshold);
      this.callback = callback;
      this.lastStates = new Map();
    }
    observe(target) {
      if (this.lastStates.has(target)) return;
      this.lastStates.set(target, null);
      observers.add(this);
      queueMicrotask(() => this.evaluate());
    }
    unobserve(target) {
      this.lastStates.delete(target);
    }
    disconnect() {
      this.lastStates.clear();
      observers.delete(this);
    }
    evaluate() {
      const entries = [];
      for (const [target, lastState] of this.lastStates) {
        const isIntersecting = target.isConnected;
        if (isIntersecting === lastState) continue;
        this.lastStates.set(target, isIntersecting);
        const boundingClientRect = target.getBoundingClientRect();
        entries.push({
          target,
          isIntersecting,
          boundingClientRect,
          intersectionRect: isIntersecting ? boundingClientRect : new DOMRect(),
          rootBounds: null,
          intersectionRatio: Number(isIntersecting),
          time: performance.now(),
        });
      }
      if (entries.length > 0) this.callback(entries, this);
    }
  };
})();

(() => {
  const guard = (fn) => {
    try {
      fn();
    } catch (_) {}
  };

  guard(() => {
    if (typeof globalThis.ResizeObserver === "undefined") {
      globalThis.ResizeObserver = class ResizeObserver {
        #callback;
        constructor(callback) {
          this.#callback = callback;
        }
        observe(target) {
          queueMicrotask(() =>
            this.#callback(
              [{ target, contentRect: target.getBoundingClientRect() }],
              this,
            ),
          );
        }
        unobserve() {}
        disconnect() {}
      };
    }
  });

  guard(() => {
    if (typeof globalThis.PerformanceObserver === "undefined") {
      globalThis.PerformanceObserver = class PerformanceObserver {
        static supportedEntryTypes = [];
        observe() {}
        disconnect() {}
        takeRecords() {
          return [];
        }
      };
    }
  });

  guard(() => {
    if (typeof Element.prototype.attachShadow === "function") return;
    const roots = new WeakMap();
    Element.prototype.attachShadow = function (init) {
      const root = document.createElement("div");
      root.host = this;
      root.mode = init.mode;
      roots.set(this, root);
      return root;
    };
    Object.defineProperty(Element.prototype, "shadowRoot", {
      configurable: true,
      get() {
        const root = roots.get(this);
        return root?.mode === "open" ? root : null;
      },
    });
  });

  guard(() => {
    for (const name of Object.getOwnPropertyNames(console))
      if (typeof console[name] === "function") console[name] = () => {};
  });

  guard(() => {
    const linkPrototype = Object.getPrototypeOf(document.createElement("link"));
    if (linkPrototype.relList) return;
    const supportedRels = new Set([
      "stylesheet",
      "preload",
      "modulepreload",
      "prefetch",
      "preconnect",
      "dns-prefetch",
      "icon",
    ]);
    Object.defineProperty(linkPrototype, "rel", {
      configurable: true,
      get() {
        return this.getAttribute("rel") ?? "";
      },
      set(value) {
        this.setAttribute("rel", value);
      },
    });
    Object.defineProperty(linkPrototype, "relList", {
      configurable: true,
      get() {
        return {
          supports: (token) => supportedRels.has(String(token).toLowerCase()),
          contains: (token) => this.rel.split(/\s+/).includes(token),
        };
      },
    });
  });

  guard(() => {
    const settleHorizonMilliseconds = 1000;
    const dueTimes = new Map();
    const nativeSetTimeout = globalThis.setTimeout;
    const nativeClearTimeout = globalThis.clearTimeout;
    globalThis.setTimeout = (handler, delay = 0, ...rest) => {
      const id = nativeSetTimeout(() => {
        dueTimes.delete(id);
        handler(...rest);
      }, delay);
      dueTimes.set(id, Date.now() + Number(delay || 0));
      return id;
    };
    globalThis.clearTimeout = (id) => {
      dueTimes.delete(id);
      nativeClearTimeout(id);
    };
    Object.defineProperty(globalThis, "__cfPendingTimers", {
      configurable: false,
      get: () => {
        const horizon = Date.now() + settleHorizonMilliseconds;
        return [...dueTimes.values()].filter((dueTime) => dueTime <= horizon)
          .length;
      },
    });
  });

  guard(() => {
    for (const name of ["setTimeout", "setInterval"]) {
      const native = globalThis[name];
      globalThis[name] = (handler, ...rest) =>
        native(
          typeof handler === "function"
            ? handler
            : new Function(String(handler)),
          ...rest,
        );
    }
  });

  guard(() => {
    if (typeof globalThis.requestIdleCallback !== "function") {
      globalThis.requestIdleCallback = (cb) =>
        setTimeout(
          () =>
            cb({
              didTimeout: false,
              timeRemaining: () => 0,
            }),
          0,
        );
      globalThis.cancelIdleCallback = (id) => clearTimeout(id);
    }
  });

  guard(() => {
    if (typeof globalThis.AbortController === "undefined") {
      const abortError = (message, name) => new DOMException(message, name);
      const abortSignal = (signal, reason) => {
        if (signal.aborted) return;
        signal.aborted = true;
        signal.reason = reason;
        signal.dispatchEvent(new Event("abort"));
      };
      class AbortSignal extends EventTarget {
        aborted = false;
        reason = undefined;
        onabort = null;

        throwIfAborted() {
          if (this.aborted) throw this.reason;
        }

        static abort(
          reason = abortError("The operation was aborted.", "AbortError"),
        ) {
          const signal = new AbortSignal();
          abortSignal(signal, reason);
          return signal;
        }

        static timeout(milliseconds) {
          const signal = new AbortSignal();
          setTimeout(
            () =>
              abortSignal(
                signal,
                abortError("The operation timed out.", "TimeoutError"),
              ),
            milliseconds,
          );
          return signal;
        }

        static any(sources) {
          const combined = new AbortSignal();
          const aborted = sources.find((source) => source.aborted);
          if (aborted) {
            abortSignal(combined, aborted.reason);
            return combined;
          }
          for (const source of sources) {
            source.addEventListener("abort", () =>
              abortSignal(combined, source.reason),
            );
          }
          return combined;
        }
      }
      class AbortController {
        constructor() {
          this.signal = new AbortSignal();
        }
        abort(reason = abortError("The operation was aborted.", "AbortError")) {
          abortSignal(this.signal, reason);
        }
      }
      globalThis.AbortSignal = AbortSignal;
      globalThis.AbortController = AbortController;
    }
  });

  guard(() => {
    if (typeof globalThis.__cfInflight !== "number")
      globalThis.__cfInflight = 0;
  });

  guard(() => {
    let domVersion = 0;
    Object.defineProperty(globalThis, "__cfDomVersion", {
      configurable: false,
      get: () => domVersion,
    });
    if (
      typeof MutationObserver === "function" &&
      typeof document !== "undefined"
    ) {
      new MutationObserver((records) => {
        domVersion += 1;
        for (const { addedNodes } of records)
          for (const node of addedNodes)
            if (node.nodeName === "LINK" && node.hasAttribute("href"))
              queueMicrotask(() => node.dispatchEvent(new Event("load")));
      }).observe(document, {
        subtree: true,
        childList: true,
        attributes: true,
        characterData: true,
      });
    }
  });
})();

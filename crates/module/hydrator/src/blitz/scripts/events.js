(() => {
  const { prototype } = EventTarget;
  const nativeAdd = prototype.addEventListener;
  const nativeRemove = prototype.removeEventListener;
  const nativeDispatch = prototype.dispatchEvent;
  const registrations = new WeakMap();

  const isHostTarget = (target) =>
    target === globalThis || target instanceof Node;
  const normalizeOptions = (options) =>
    typeof options === "object" && options !== null
      ? options
      : { capture: Boolean(options) };
  const matches = (type, listener, capture) => (entry) =>
    entry.type === type &&
    entry.listener === listener &&
    entry.capture === capture;

  const unregister = (target, type, listener, capture) => {
    const entries = registrations.get(target) ?? [];
    const index = entries.findIndex(matches(type, listener, capture));
    if (index === -1) return;
    const [entry] = entries.splice(index, 1);
    nativeRemove.call(target, type, entry.wrapper, capture);
  };

  prototype.addEventListener = function addEventListener(
    type,
    listener,
    options,
  ) {
    const target = this ?? globalThis;
    if (!isHostTarget(target) || listener == null)
      return nativeAdd.call(target, type, listener, options);
    const { capture, once, passive, signal } = normalizeOptions(options);
    const capturing = Boolean(capture);
    const entries = registrations.get(target) ?? [];
    if (signal?.aborted || entries.some(matches(type, listener, capturing)))
      return;
    const wrapper = function (event) {
      if (once) unregister(target, type, listener, capturing);
      return typeof listener === "function"
        ? listener.call(this, event)
        : listener.handleEvent(event);
    };
    entries.push({ type, listener, capture: capturing, wrapper });
    registrations.set(target, entries);
    nativeAdd.call(target, type, wrapper, { capture, passive });
    signal?.addEventListener(
      "abort",
      () => unregister(target, type, listener, capturing),
      { once: true },
    );
  };

  prototype.removeEventListener = function removeEventListener(
    type,
    listener,
    options,
  ) {
    const target = this ?? globalThis;
    if (!isHostTarget(target))
      return nativeRemove.call(target, type, listener, options);
    unregister(
      target,
      type,
      listener,
      Boolean(normalizeOptions(options).capture),
    );
  };

  globalThis.addEventListener = prototype.addEventListener;
  globalThis.removeEventListener = prototype.removeEventListener;

  prototype.dispatchEvent = function dispatchEvent(event) {
    if (!isHostTarget(this)) this[`on${event.type}`]?.call(this, event);
    return nativeDispatch.call(this, event);
  };
})();

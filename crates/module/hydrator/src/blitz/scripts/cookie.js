(() => {
  const host = globalThis.__cfCookie;
  delete globalThis.__cfCookie;
  Object.defineProperty(document, "cookie", {
    get: () => host("get"),
    set: (value) => host("set", String(value)),
    configurable: true,
    enumerable: true,
  });
})();

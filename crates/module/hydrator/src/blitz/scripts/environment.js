(() => {
  const {
    navigator: navigatorProfile,
    window: windowProfile,
    media,
  } = globalThis.__cfProfile;
  const { innerWidth: viewportWidth, innerHeight: viewportHeight } =
    windowProfile;

  const define = (target, properties) => {
    for (const [name, value] of Object.entries(properties)) {
      Object.defineProperty(target, name, {
        value,
        configurable: true,
        enumerable: true,
      });
    }
  };

  define(navigator, {
    ...navigatorProfile,
    languages: Object.freeze([...navigatorProfile.languages]),
  });
  define(globalThis, {
    screen: Object.freeze({ width: viewportWidth, height: viewportHeight }),
  });
})();

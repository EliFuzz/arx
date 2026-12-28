(() => {
  const host = globalThis.__cfStorage;
  delete globalThis.__cfStorage;
  const LOCAL_AREA = 0;
  const SESSION_AREA = 1;
  const quotaError = () =>
    Object.assign(new Error("The quota has been exceeded."), {
      name: "QuotaExceededError",
      code: 22,
    });

  class Storage {
    #area;
    constructor(area) {
      this.#area = area;
    }
    get length() {
      return host("length", this.#area);
    }
    key(index) {
      return host("key", this.#area, index);
    }
    getItem(key) {
      return host("get", this.#area, String(key));
    }
    setItem(key, value) {
      if (!host("set", this.#area, String(key), String(value)))
        throw quotaError();
    }
    removeItem(key) {
      host("remove", this.#area, String(key));
    }
    clear() {
      host("clear", this.#area);
    }
    get [Symbol.toStringTag]() {
      return "Storage";
    }
  }

  const createStorage = (area) => {
    const storage = new Storage(area);
    const keys = () =>
      Array.from({ length: storage.length }, (_, index) => storage.key(index));
    const isEntry = (property) =>
      typeof property === "string" && !(property in Storage.prototype);
    return new Proxy(storage, {
      get: (_, property) => {
        if (isEntry(property)) return storage.getItem(property) ?? undefined;
        const value = Reflect.get(storage, property, storage);
        return typeof value === "function" ? value.bind(storage) : value;
      },
      set: (_, property, value) => {
        if (typeof property !== "string") return false;
        storage.setItem(property, value);
        return true;
      },
      deleteProperty: (_, property) => {
        storage.removeItem(property);
        return true;
      },
      has: (_, property) =>
        property in Storage.prototype ||
        (typeof property === "string" && storage.getItem(property) !== null),
      ownKeys: keys,
      getOwnPropertyDescriptor: (_, property) =>
        isEntry(property) && storage.getItem(property) !== null
          ? {
              value: storage.getItem(property),
              writable: true,
              enumerable: true,
              configurable: true,
            }
          : undefined,
    });
  };

  class StorageEvent extends Event {
    constructor(type, init = {}) {
      super(type, init);
      Object.setPrototypeOf(this, new.target.prototype);
      this.key = init.key ?? null;
      this.oldValue = init.oldValue ?? null;
      this.newValue = init.newValue ?? null;
      this.url = init.url ?? "";
      this.storageArea = init.storageArea ?? null;
    }
  }

  const storages = {
    localStorage: createStorage(LOCAL_AREA),
    sessionStorage: createStorage(SESSION_AREA),
  };
  globalThis.Storage = Storage;
  globalThis.StorageEvent = StorageEvent;
  for (const [name, storage] of Object.entries(storages)) {
    Object.defineProperty(globalThis, name, {
      value: storage,
      configurable: true,
      enumerable: true,
    });
  }
  globalThis.__cfStorageEvent = (detail) =>
    globalThis.dispatchEvent(
      new StorageEvent("storage", {
        ...detail,
        storageArea: storages.localStorage,
      }),
    );
})();

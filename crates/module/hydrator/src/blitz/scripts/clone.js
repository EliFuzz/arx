(() => {
  const TRANSFER = Symbol.for("web.structuredClone.transfer");
  const INTERNALS = Symbol.for("web.structuredClone.internals");
  const UNCLONEABLE = [WeakMap, WeakSet, WeakRef, Promise, Symbol];
  const PRIMITIVE_WRAPPERS = [Number, String, Boolean, BigInt];
  const NATIVE_ERRORS = [
    "EvalError",
    "RangeError",
    "ReferenceError",
    "SyntaxError",
    "TypeError",
    "URIError",
  ];

  const dataCloneError = (description) =>
    Object.assign(new Error(`${description} could not be cloned.`), {
      name: "DataCloneError",
      code: 25,
    });

  const brandOf = (value) => Object.prototype.toString.call(value).slice(8, -1);
  const isTransferable = (value) => typeof value?.[TRANSFER] === "function";
  const isInstanceOfAny = (value, constructors) =>
    constructors.some((constructor) => value instanceof constructor);
  const isOrdinary = (copy) =>
    Array.isArray(copy) || Object.getPrototypeOf(copy) === Object.prototype;

  const copyBuffer = (buffer) => {
    if (buffer.detached) throw dataCloneError("A detached ArrayBuffer");
    const copy = buffer.resizable
      ? new ArrayBuffer(buffer.byteLength, {
          maxByteLength: buffer.maxByteLength,
        })
      : new ArrayBuffer(buffer.byteLength);
    new Uint8Array(copy).set(new Uint8Array(buffer));
    return copy;
  };

  const copyView = (view, seen) => {
    const buffer = clone(view.buffer, seen);
    const length = view instanceof DataView ? view.byteLength : view.length;
    return new globalThis[brandOf(view)](buffer, view.byteOffset, length);
  };

  const copyError = (error) => {
    const Constructor = NATIVE_ERRORS.includes(error.name)
      ? globalThis[error.name]
      : Error;
    const copy = new Constructor(String(error.message));
    if (typeof error.stack === "string")
      Object.defineProperty(copy, "stack", {
        value: error.stack,
        writable: true,
        configurable: true,
      });
    return copy;
  };

  const shallowCopy = (value, seen) => {
    if (value instanceof Date) return new Date(value.getTime());
    if (value instanceof RegExp) return new RegExp(value.source, value.flags);
    if (value instanceof ArrayBuffer) return copyBuffer(value);
    if (value instanceof SharedArrayBuffer) return value;
    if (ArrayBuffer.isView(value)) return copyView(value, seen);
    if (value instanceof Map) return new Map();
    if (value instanceof Set) return new Set();
    if (value instanceof Error) return copyError(value);
    if (isInstanceOfAny(value, PRIMITIVE_WRAPPERS))
      return Object(value.valueOf());
    return Array.isArray(value) ? new Array(value.length) : {};
  };

  const copyContents = (value, copy, seen) => {
    if (value instanceof Map) {
      for (const [key, entry] of value)
        copy.set(clone(key, seen), clone(entry, seen));
    } else if (value instanceof Set) {
      for (const entry of value) copy.add(clone(entry, seen));
    } else if (value instanceof Error) {
      if (Object.hasOwn(value, "cause")) copy.cause = clone(value.cause, seen);
    } else if (isOrdinary(copy)) {
      for (const key of Object.keys(value)) copy[key] = clone(value[key], seen);
    }
  };

  const clone = (value, seen) => {
    if (typeof value === "function" || typeof value === "symbol")
      throw dataCloneError(String(value));
    if (value === null || typeof value !== "object") return value;
    if (seen.has(value)) return seen.get(value);
    if (isInstanceOfAny(value, UNCLONEABLE) || isTransferable(value))
      throw dataCloneError(`A ${brandOf(value)}`);
    const copy = shallowCopy(value, seen);
    seen.set(value, copy);
    copyContents(value, copy, seen);
    return copy;
  };

  const prepareTransfer = (item) => {
    if (item instanceof ArrayBuffer)
      return [copyBuffer(item), () => item.transfer()];
    if (isTransferable(item)) return item[TRANSFER]();
    throw dataCloneError("A value that is not transferable");
  };

  const cloneWithTransfer = (value, transfer) => {
    const seen = new Map();
    const commits = [];
    const transferred = [];
    for (const item of transfer) {
      if (seen.has(item)) throw dataCloneError("A duplicate transferable");
      const [copy, commit] = prepareTransfer(item);
      seen.set(item, copy);
      commits.push(commit);
      transferred.push(copy);
    }
    const result = clone(value, seen);
    for (const commit of commits) commit();
    return { value: result, transferred };
  };

  globalThis.structuredClone = (value, options) =>
    cloneWithTransfer(value, Array.from(options?.transfer ?? [])).value;
  Object.defineProperty(globalThis.structuredClone, INTERNALS, {
    value: { cloneWithTransfer, dataCloneError },
  });
})();

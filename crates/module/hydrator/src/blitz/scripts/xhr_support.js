(() => {
  const { binaryBody, blobBytes } = globalThis.__cfCodec;

  const STATES = {
    UNSENT: 0,
    OPENED: 1,
    HEADERS_RECEIVED: 2,
    LOADING: 3,
    DONE: 4,
  };
  const CHUNK_BYTES = 65536;
  const RESPONSE_TYPES = [
    "",
    "text",
    "json",
    "arraybuffer",
    "blob",
    "document",
  ];
  const PROGRESS_TYPES = [
    "loadstart",
    "progress",
    "abort",
    "error",
    "load",
    "timeout",
    "loadend",
  ];
  const TOKEN = /^[!#$%&'*+\-.^_`|~0-9A-Za-z]+$/;
  const FORBIDDEN_METHOD = /^(connect|trace|track)$/i;
  const NORMALIZED_METHOD = /^(delete|get|head|options|post|put)$/i;
  const SET_COOKIE = /^set-cookie2?$/;

  const failure = (name, message) => new DOMException(message, name);

  const parseMime = (value) => {
    const [essence, ...parameters] = String(value).split(";");
    const type = essence.trim().toLowerCase();
    if (!/^[^\s/]+\/[^\s/]+$/.test(type)) return null;
    const charset = parameters
      .map((parameter) => /^\s*charset\s*=\s*"?([^";\s]+)/i.exec(parameter))
      .find(Boolean)?.[1];
    return { type, charset };
  };

  const dispatch = (target, type, loaded = 0, total = 0) => {
    const event =
      type === "readystatechange"
        ? new Event(type)
        : new ProgressEvent(type, {
            lengthComputable: total > 0,
            loaded,
            total,
          });
    Object.defineProperty(event, "target", { value: target });
    try {
      target.dispatchEvent(event);
    } catch (error) {
      globalThis.reportError?.(error);
    }
  };

  const defineHandlers = (target, types) => {
    for (const type of types) target[`on${type}`] = null;
  };

  const requestPayload = (body, method) => {
    if (body == null || method === "GET" || method === "HEAD")
      return { body: null, size: 0 };
    if (body instanceof Blob) {
      const bytes = blobBytes(body);
      return { body: bytes, size: bytes.length, contentType: body.type };
    }
    const bytes = binaryBody(body);
    return {
      body,
      size: bytes
        ? bytes.length
        : new TextEncoder().encode(String(body)).length,
    };
  };

  class XMLHttpRequestUpload extends EventTarget {
    constructor() {
      super();
      defineHandlers(this, PROGRESS_TYPES);
    }
    get [Symbol.toStringTag]() {
      return "XMLHttpRequestUpload";
    }
  }

  globalThis.__cfXhrSupport = {
    STATES,
    CHUNK_BYTES,
    RESPONSE_TYPES,
    PROGRESS_TYPES,
    TOKEN,
    FORBIDDEN_METHOD,
    NORMALIZED_METHOD,
    SET_COOKIE,
    failure,
    parseMime,
    dispatch,
    defineHandlers,
    requestPayload,
    XMLHttpRequestUpload,
  };
})();

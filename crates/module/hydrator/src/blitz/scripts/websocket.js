(() => {
  const { namedError } = globalThis.__cfCodec;
  const CONNECTING = 0;
  const OPEN = 1;
  const CLOSING = 2;
  const CLOSED = 3;
  const MAX_CLOSE_REASON_BYTES = 123;
  const PROTOCOL_TOKEN = /^[!#$%&'*+\-.^_`|~0-9A-Za-z]+$/;
  const SOCKET_SCHEMES = {
    "http:": "ws:",
    "https:": "wss:",
    "ws:": "ws:",
    "wss:": "wss:",
  };
  const normalizeUrl = (input) => {
    let resolved;
    try {
      resolved = new URL(String(input), location.href);
    } catch (_) {
      throw namedError("SyntaxError", `The URL '${input}' is invalid.`);
    }
    const scheme = SOCKET_SCHEMES[resolved.protocol];
    if (!scheme)
      throw namedError(
        "SyntaxError",
        `The URL's scheme must be either 'http', 'https', 'ws', or 'wss'.`,
      );
    if (resolved.hash)
      throw namedError(
        "SyntaxError",
        "The URL contains a fragment identifier.",
      );
    return scheme + resolved.href.slice(resolved.protocol.length);
  };

  const normalizeProtocols = (protocols) => {
    const list = typeof protocols === "string" ? [protocols] : [...protocols];
    if (list.some((protocol) => !PROTOCOL_TOKEN.test(protocol))) {
      throw namedError("SyntaxError", "The subprotocol is invalid.");
    }
    if (new Set(list).size !== list.length)
      throw namedError("SyntaxError", "The subprotocol is duplicated.");
    return list;
  };

  class CloseEvent extends Event {
    constructor(type, init = {}) {
      super(type, init);
      Object.setPrototypeOf(this, new.target.prototype);
      this.wasClean = init.wasClean ?? false;
      this.code = init.code ?? 0;
      this.reason = init.reason ?? "";
    }
  }

  class WebSocket extends EventTarget {
    onopen = null;
    onerror = null;
    onmessage = null;
    onclose = null;
    #url;
    #readyState = CONNECTING;
    #binaryType = "blob";

    constructor(url, protocols = []) {
      super();
      this.#url = normalizeUrl(url);
      normalizeProtocols(protocols);
      setTimeout(() => this.#fail(), 0);
    }

    get url() {
      return this.#url;
    }
    get readyState() {
      return this.#readyState;
    }
    get protocol() {
      return "";
    }
    get extensions() {
      return "";
    }
    get bufferedAmount() {
      return 0;
    }
    get binaryType() {
      return this.#binaryType;
    }
    set binaryType(value) {
      if (value === "blob" || value === "arraybuffer") this.#binaryType = value;
    }

    send() {
      if (this.#readyState === CONNECTING) {
        throw namedError(
          "InvalidStateError",
          "WebSocket is still in CONNECTING state.",
        );
      }
    }

    close(code, reason) {
      if (
        code !== undefined &&
        code !== 1000 &&
        !(code >= 3000 && code <= 4999)
      ) {
        throw namedError(
          "InvalidAccessError",
          "The close code must be either 1000, or between 3000 and 4999.",
        );
      }
      const text = reason === undefined ? "" : String(reason);
      if (new TextEncoder().encode(text).length > MAX_CLOSE_REASON_BYTES) {
        throw namedError(
          "SyntaxError",
          "The close reason must not be greater than 123 UTF-8 bytes.",
        );
      }
      if (this.#readyState === CONNECTING) this.#readyState = CLOSING;
    }

    #fail() {
      this.#readyState = CLOSED;
      this.dispatchEvent(new Event("error"));
      this.dispatchEvent(new CloseEvent("close", { code: 1006 }));
    }
  }

  const states = { CONNECTING, OPEN, CLOSING, CLOSED };
  for (const [name, value] of Object.entries(states)) {
    const descriptor = { value, enumerable: true };
    Object.defineProperty(WebSocket, name, descriptor);
    Object.defineProperty(WebSocket.prototype, name, descriptor);
  }
  Object.assign(globalThis, { WebSocket, CloseEvent });
})();

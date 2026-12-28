(() => {
  const { encodeBase64 } = globalThis.__cfCodec;
  const {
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
  } = globalThis.__cfXhrSupport;
  const ResponseBody = globalThis.__cfXhrResponse;
  const { UNSENT, OPENED, HEADERS_RECEIVED, LOADING, DONE } = STATES;

  class XMLHttpRequest extends EventTarget {
    #state = UNSENT;
    #request = null;
    #controller = null;
    #synchronous = false;
    #uploadComplete = true;
    #method = "GET";
    #url = "";
    #requestHeaders = [];
    #responseType = "";
    #timeout = 0;
    #withCredentials = false;
    #overrideMime = null;
    #upload = new XMLHttpRequestUpload();
    #response = null;
    #body = null;
    #responseHeaders = new Map();
    #loaded = 0;

    constructor() {
      super();
      defineHandlers(this, ["readystatechange", ...PROGRESS_TYPES]);
    }

    get [Symbol.toStringTag]() {
      return "XMLHttpRequest";
    }
    get readyState() {
      return this.#state;
    }
    get status() {
      return this.#response?.status ?? 0;
    }
    get statusText() {
      return "";
    }
    get responseURL() {
      return this.#response?.url ?? "";
    }
    get upload() {
      return this.#upload;
    }
    get responseType() {
      return this.#responseType;
    }
    set responseType(type) {
      this.#requireNotFinishing(
        "The response type cannot be set while loading or done.",
      );
      if (this.#synchronous) {
        throw failure(
          "InvalidAccessError",
          "The response type cannot be set on synchronous requests.",
        );
      }
      if (RESPONSE_TYPES.includes(String(type)))
        this.#responseType = String(type);
    }
    get timeout() {
      return this.#timeout;
    }
    set timeout(milliseconds) {
      if (this.#synchronous) {
        throw failure(
          "InvalidAccessError",
          "The timeout cannot be set on synchronous requests.",
        );
      }
      this.#timeout = milliseconds >>> 0;
    }
    get withCredentials() {
      return this.#withCredentials;
    }
    set withCredentials(value) {
      if ((this.#state !== UNSENT && this.#state !== OPENED) || this.#request) {
        throw failure(
          "InvalidStateError",
          "withCredentials cannot be set after send().",
        );
      }
      this.#withCredentials = Boolean(value);
    }
    get responseText() {
      this.#requireType("responseText", "", "text");
      return this.#body && this.#state >= LOADING
        ? this.#body.visibleText(this.#loaded, this.#state === DONE)
        : "";
    }
    get responseXML() {
      this.#requireType("responseXML", "", "document");
      return this.#body && this.#state === DONE
        ? this.#body.document(this.#responseType)
        : null;
    }
    get response() {
      if (this.#responseType === "" || this.#responseType === "text")
        return this.responseText;
      return this.#body && this.#state === DONE
        ? this.#body.value(this.#responseType)
        : null;
    }

    open(method, url, asynchronous = true, user = null, password = null) {
      method = String(method);
      if (!TOKEN.test(method))
        throw failure("SyntaxError", `'${method}' is not a valid HTTP method.`);
      if (FORBIDDEN_METHOD.test(method)) {
        throw failure(
          "SecurityError",
          `'${method}' HTTP method is unsupported.`,
        );
      }
      let target;
      try {
        target = new URL(String(url), location.href);
      } catch (_) {
        throw failure("SyntaxError", `Failed to parse URL from ${url}.`);
      }
      if (!asynchronous && (this.#timeout !== 0 || this.#responseType !== "")) {
        throw failure(
          "InvalidAccessError",
          "Synchronous requests must not set timeout or responseType.",
        );
      }
      this.#controller?.abort();
      this.#request = null;
      this.#clearResponse();
      this.#method = NORMALIZED_METHOD.test(method)
        ? method.toUpperCase()
        : method;
      this.#url = target.href;
      this.#synchronous = !asynchronous;
      this.#requestHeaders =
        user === null
          ? []
          : [
              [
                "authorization",
                `Basic ${encodeBase64(new TextEncoder().encode(`${user}:${password ?? ""}`))}`,
              ],
            ];
      if (this.#state !== OPENED) this.#setState(OPENED);
    }

    setRequestHeader(name, value) {
      this.#requireOpened();
      name = String(name);
      value = String(value).trim();
      if (!TOKEN.test(name) || /[\0\r\n]/.test(value)) {
        throw failure("SyntaxError", `'${name}' is not a valid HTTP header.`);
      }
      const existing = this.#requestHeaders.find(
        ([key]) => key.toLowerCase() === name.toLowerCase(),
      );
      if (existing) existing[1] += `, ${value}`;
      else this.#requestHeaders.push([name, value]);
    }

    overrideMimeType(mime) {
      this.#requireNotFinishing(
        "The MIME type cannot be overridden while loading or done.",
      );
      this.#overrideMime = parseMime(mime)
        ? String(mime)
        : "application/octet-stream";
    }

    send(body = null) {
      this.#requireOpened();
      const payload = requestPayload(body, this.#method);
      if (
        payload.contentType &&
        !this.#requestHeaders.some(
          ([name]) => name.toLowerCase() === "content-type",
        )
      ) {
        this.#requestHeaders.push(["content-type", payload.contentType]);
      }
      const request = (this.#request = {});
      this.#uploadComplete = payload.body === null;
      this.#controller = new AbortController();
      const options = {
        method: this.#method,
        headers: this.#requestHeaders,
        body: payload.body,
        signal: this.#controller.signal,
        timeout: this.#timeout,
        credentials: this.#withCredentials ? "include" : "same-origin",
      };
      if (this.#synchronous) return this.#sendSynchronously(options);
      const pending = globalThis.__cfHttpFetch(this.#url, options);
      dispatch(this, "loadstart");
      if (!this.#uploadComplete)
        dispatch(this.#upload, "loadstart", 0, payload.size);
      pending.then(
        (response) =>
          this.#request === request &&
          this.#receive(request, response, payload.size),
        (error) =>
          this.#request === request &&
          this.#terminate(error.name === "TimeoutError" ? "timeout" : "error"),
      );
    }

    abort() {
      const sending = this.#request !== null;
      this.#controller?.abort();
      if (sending) this.#terminate("abort");
      if (this.#state === DONE) {
        this.#state = UNSENT;
        this.#clearResponse();
      }
    }

    getResponseHeader(name) {
      return this.#responseHeaders.get(String(name).toLowerCase()) ?? null;
    }

    getAllResponseHeaders() {
      return [...this.#responseHeaders]
        .sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0))
        .map(([name, value]) => `${name}: ${value}\r\n`)
        .join("");
    }

    #setState(state) {
      this.#state = state;
      dispatch(this, "readystatechange");
    }

    #clearResponse() {
      this.#response = null;
      this.#body = null;
      this.#responseHeaders = new Map();
      this.#loaded = 0;
    }

    #store(response) {
      this.#response = response;
      this.#body = new ResponseBody(response, () => this.#overrideMime);
      this.#responseHeaders = new Map(
        Object.entries(response.headers).filter(
          ([name]) => !SET_COOKIE.test(name),
        ),
      );
    }

    #terminate(type) {
      this.#request = null;
      this.#clearResponse();
      this.#state = DONE;
      if (this.#synchronous)
        throw failure("NetworkError", `Failed to load '${this.#url}'.`);
      dispatch(this, "readystatechange");
      if (!this.#uploadComplete) {
        this.#uploadComplete = true;
        dispatch(this.#upload, type);
        dispatch(this.#upload, "loadend");
      }
      dispatch(this, type);
      dispatch(this, "loadend");
    }

    #sendSynchronously(options) {
      const response = globalThis.__cfHttpFetchSync(this.#url, options);
      if (!response) return this.#terminate("error");
      this.#request = null;
      this.#store(response);
      this.#loaded = this.#body.bytes().length;
      this.#setState(DONE);
      dispatch(this, "load", this.#loaded, this.#loaded);
      dispatch(this, "loadend", this.#loaded, this.#loaded);
    }

    async #receive(request, response, uploadSize) {
      const active = () => this.#request === request;
      this.#store(response);
      if (!this.#uploadComplete) {
        this.#uploadComplete = true;
        for (const type of ["progress", "load", "loadend"]) {
          dispatch(this.#upload, type, uploadSize, uploadSize);
          if (!active()) return;
        }
      }
      this.#setState(HEADERS_RECEIVED);
      if (!active()) return;
      const total = this.#body.bytes().length;
      const length =
        Number(this.#responseHeaders.get("content-length")) === total
          ? total
          : 0;
      for (;;) {
        this.#loaded = Math.min(this.#loaded + CHUNK_BYTES, total);
        if (this.#state === HEADERS_RECEIVED) {
          this.#setState(LOADING);
          if (!active()) return;
        }
        dispatch(this, "progress", this.#loaded, length);
        if (!active()) return;
        if (this.#loaded === total) break;
        await null;
        if (!active()) return;
      }
      this.#request = null;
      this.#setState(DONE);
      dispatch(this, "load", total, total);
      dispatch(this, "loadend", total, total);
    }

    #requireOpened() {
      if (this.#state !== OPENED || this.#request) {
        throw failure(
          "InvalidStateError",
          "The object's state must be OPENED.",
        );
      }
    }

    #requireNotFinishing(message) {
      if (this.#state === LOADING || this.#state === DONE) {
        throw failure("InvalidStateError", message);
      }
    }

    #requireType(property, ...types) {
      if (!types.includes(this.#responseType)) {
        throw failure(
          "InvalidStateError",
          `The ${property} property is only accessible when responseType is ${types.map((type) => `'${type}'`).join(" or ")} (was '${this.#responseType}').`,
        );
      }
    }
  }

  Object.assign(XMLHttpRequest, STATES);
  Object.assign(XMLHttpRequest.prototype, STATES);
  globalThis.XMLHttpRequest = XMLHttpRequest;
  globalThis.XMLHttpRequestUpload = XMLHttpRequestUpload;
})();

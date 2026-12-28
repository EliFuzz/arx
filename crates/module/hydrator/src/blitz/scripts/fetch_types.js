(() => {
  const { bytesOf, entriesOf } = globalThis.__cfCodec;
  const BODY_CHUNK_BYTES = 16384;

  class Headers {
    constructor(init) {
      this._map = new Map();
      entriesOf(init).forEach(([name, value]) => this.append(name, value));
    }
    append(name, value) {
      const key = String(name).toLowerCase();
      const previous = this._map.get(key);
      this._map.set(
        key,
        previous === undefined ? String(value) : `${previous}, ${value}`,
      );
    }
    set(name, value) {
      this._map.set(String(name).toLowerCase(), String(value));
    }
    get(name) {
      return this._map.get(String(name).toLowerCase()) ?? null;
    }
    has(name) {
      return this._map.has(String(name).toLowerCase());
    }
    delete(name) {
      this._map.delete(String(name).toLowerCase());
    }
    forEach(callback) {
      this._map.forEach((value, key) => callback(value, key, this));
    }
    entries() {
      return this._map.entries();
    }
    keys() {
      return this._map.keys();
    }
    values() {
      return this._map.values();
    }
    [Symbol.iterator]() {
      return this._map.entries();
    }
  }

  class Response {
    constructor(body, init = {}) {
      this._body = body == null ? "" : String(body);
      this.status = init.status ?? 200;
      this.statusText = init.statusText ?? "";
      this.headers = new Headers(init.headers);
      this.url = init.url ?? "";
      this.type = init.type ?? "default";
      this._base64 = init.base64 ?? null;
    }
    get ok() {
      return this.status >= 200 && this.status < 300;
    }
    get body() {
      this._stream ??= this._createBodyStream();
      return this._stream;
    }
    get bodyUsed() {
      return this._stream?.locked === true;
    }
    _createBodyStream() {
      const bytes = bytesOf(this._body, this._base64);
      return new ReadableStream({
        start: (controller) => {
          for (
            let offset = 0;
            offset < bytes.length;
            offset += BODY_CHUNK_BYTES
          ) {
            controller.enqueue(bytes.slice(offset, offset + BODY_CHUNK_BYTES));
          }
          controller.close();
        },
      });
    }
    text() {
      return Promise.resolve(this._body);
    }
    json() {
      return this.text().then(JSON.parse);
    }
    arrayBuffer() {
      return Promise.resolve(bytesOf(this._body, this._base64).buffer);
    }
    clone() {
      const { status, statusText, headers, url, type, _base64: base64 } = this;
      return new Response(this._body, {
        status,
        statusText,
        headers,
        url,
        type,
        base64,
      });
    }
  }

  globalThis.Headers = Headers;
  globalThis.Response = Response;
})();

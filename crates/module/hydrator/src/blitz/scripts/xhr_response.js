(() => {
  const { bytesOf, encodeBase64 } = globalThis.__cfCodec;
  const { parseMime } = globalThis.__cfXhrSupport;

  const XML_MIME = /^(?:text|application)\/xml$|\+xml$/;

  class ResponseBody {
    #response;
    #overrideMime;
    #cache = {};

    constructor(response, overrideMime) {
      this.#response = response;
      this.#overrideMime = overrideMime;
    }

    #memo(key, compute) {
      return key in this.#cache
        ? this.#cache[key]
        : (this.#cache[key] = compute());
    }

    mimeType() {
      return (
        this.#overrideMime() ?? this.#response.headers["content-type"] ?? ""
      );
    }

    bytes() {
      return this.#memo("bytes", () =>
        bytesOf(this.#response.body, this.#response.base64),
      );
    }

    text() {
      return this.#memo("text", () => {
        const charset = parseMime(this.#overrideMime() ?? "")?.charset;
        return charset
          ? globalThis.__cfDecodeText(
              this.#response.base64 ?? encodeBase64(this.bytes()),
              charset,
            )
          : this.#response.body;
      });
    }

    visibleText(loaded, done) {
      const text = this.text();
      if (done) return text;
      const total = this.bytes().length;
      const end = total ? Math.floor((text.length * loaded) / total) : 0;
      const code = text.charCodeAt(end - 1);
      return text.slice(0, code >= 0xd800 && code < 0xdc00 ? end - 1 : end);
    }

    value(responseType) {
      return this.#memo("object", () => {
        switch (responseType) {
          case "json":
            try {
              return JSON.parse(this.text());
            } catch (_) {
              return null;
            }
          case "arraybuffer":
            return this.bytes().buffer;
          case "blob":
            return new Blob([this.bytes()], { type: this.mimeType() });
          default:
            return this.document(responseType);
        }
      });
    }

    document(responseType) {
      return this.#memo("document", () => {
        const type = parseMime(this.mimeType())?.type ?? "";
        const html = type === "text/html" && responseType === "document";
        const xml = XML_MIME.test(type);
        if (!html && !xml) return null;
        const document = new DOMParser().parseFromString(
          this.text(),
          html ? "text/html" : "application/xml",
        );
        return xml && document.documentElement?.nodeName === "parsererror"
          ? null
          : document;
      });
    }
  }

  globalThis.__cfXhrResponse = ResponseBody;
})();

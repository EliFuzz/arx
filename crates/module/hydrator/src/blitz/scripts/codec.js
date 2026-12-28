(() => {
  const ALPHABET =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

  const encodeBase64 = (bytes) => {
    let encoded = "";
    for (let i = 0; i < bytes.length; i += 3) {
      const group =
        (bytes[i] << 16) | ((bytes[i + 1] ?? 0) << 8) | (bytes[i + 2] ?? 0);
      encoded +=
        ALPHABET[group >> 18] +
        ALPHABET[(group >> 12) & 63] +
        (i + 1 < bytes.length ? ALPHABET[(group >> 6) & 63] : "=") +
        (i + 2 < bytes.length ? ALPHABET[group & 63] : "=");
    }
    return encoded;
  };

  const decodeBase64 = (encoded) => {
    const digits = encoded.replace(/=+$/, "");
    const bytes = new Uint8Array(Math.floor((digits.length * 3) / 4));
    let buffer = 0;
    let bits = 0;
    let index = 0;
    for (const digit of digits) {
      buffer = ((buffer << 6) | ALPHABET.indexOf(digit)) & 0xffffff;
      bits += 6;
      if (bits >= 8) {
        bits -= 8;
        bytes[index++] = (buffer >> bits) & 255;
      }
    }
    return bytes;
  };

  const binaryBody = (body) => {
    if (ArrayBuffer.isView(body)) {
      return new Uint8Array(body.buffer, body.byteOffset, body.byteLength);
    }
    return body instanceof ArrayBuffer ? new Uint8Array(body) : null;
  };

  const bytesOf = (text, base64) =>
    base64 == null ? new TextEncoder().encode(text) : decodeBase64(base64);

  const namedError = (name, message) =>
    Object.assign(new Error(message), { name });

  const entriesOf = (init) => {
    if (init == null) {
      return [];
    }
    if (Array.isArray(init)) {
      return init;
    }
    if (typeof init.forEach === "function") {
      const entries = [];
      init.forEach((value, key) => entries.push([key, value]));
      return entries;
    }
    return Object.entries(init);
  };

  globalThis.atob = (encoded) =>
    String.fromCharCode(...decodeBase64(String(encoded).replace(/\s+/g, "")));

  globalThis.btoa = (text) =>
    encodeBase64(Uint8Array.from(String(text), (char) => char.charCodeAt(0)));

  globalThis.__cfCodec = {
    bytesOf,
    encodeBase64,
    decodeBase64,
    binaryBody,
    namedError,
    entriesOf,
  };
})();

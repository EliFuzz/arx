(() => {
  const TRANSFER = Symbol.for("web.structuredClone.transfer");
  const { cloneWithTransfer, dataCloneError } =
    structuredClone[Symbol.for("web.structuredClone.internals")];

  class MessageEvent extends Event {
    constructor(type, init = {}) {
      super(type, init);
      Object.setPrototypeOf(this, new.target.prototype);
      this.data = init.data ?? null;
      this.origin = init.origin ?? "";
      this.lastEventId = init.lastEventId ?? "";
      this.source = init.source ?? null;
      this.ports = Object.freeze([...(init.ports ?? [])]);
    }
  }

  class MessagePort extends EventTarget {
    #peer = null;
    #queue = [];
    #started = false;
    #closed = false;
    #handler = null;
    static connect(first, second) {
      first.#peer = second;
      second.#peer = first;
    }
    get onmessage() {
      return this.#handler;
    }
    set onmessage(handler) {
      this.#handler = typeof handler === "function" ? handler : null;
      this.start();
    }
    postMessage(message, transferOrOptions) {
      const transfer = Array.from(
        Array.isArray(transferOrOptions)
          ? transferOrOptions
          : (transferOrOptions?.transfer ?? []),
      );
      if (transfer.includes(this))
        throw dataCloneError("The posting MessagePort");
      const { value, transferred } = cloneWithTransfer(message, transfer);
      this.#peer?.#receive({
        data: value,
        ports: transferred.filter((item) => item instanceof MessagePort),
      });
    }
    [TRANSFER]() {
      const moved = new MessagePort();
      return [
        moved,
        () => {
          moved.#peer = this.#peer;
          moved.#queue = this.#queue;
          moved.#closed = this.#closed;
          if (moved.#peer) moved.#peer.#peer = moved;
          this.#peer = null;
          this.#queue = [];
          this.#closed = true;
        },
      ];
    }
    start() {
      this.#started = true;
      this.#scheduleFlush();
    }
    close() {
      this.#closed = true;
      if (this.#peer) this.#peer.#closed = true;
    }
    #receive(entry) {
      this.#queue.push(entry);
      this.#scheduleFlush();
    }
    #scheduleFlush() {
      if (!this.#started || !this.#queue.length) return;
      setTimeout(() => {
        while (this.#queue.length && !this.#closed) {
          this.dispatchEvent(new MessageEvent("message", this.#queue.shift()));
        }
      }, 0);
    }
  }

  class MessageChannel {
    constructor() {
      this.port1 = new MessagePort();
      this.port2 = new MessagePort();
      MessagePort.connect(this.port1, this.port2);
    }
  }

  Object.assign(globalThis, { MessageEvent, MessagePort, MessageChannel });
})();

(() => {
  const readResult = (value, done) => ({ value, done });

  class ReadableStream {
    #source;
    #highWaterMark;
    #controller;
    #queue = [];
    #readRequests = [];
    #state = "readable";
    #storedError;
    #started = false;
    #closeRequested = false;
    #pulling = false;
    #pullAgain = false;
    #locked = false;
    #closed;
    #settleClosed;

    constructor(source = {}, strategy = {}) {
      this.#source = source;
      this.#highWaterMark = strategy.highWaterMark ?? 1;
      this.#closed = new Promise((resolve, reject) => {
        this.#settleClosed = { resolve, reject };
      });
      this.#closed.catch(() => {});
      const stream = this;
      this.#controller = {
        enqueue: (chunk) => stream.#enqueue(chunk),
        close: () => stream.#requestClose(),
        error: (reason) => stream.#fail(reason),
        get desiredSize() {
          return stream.#desiredSize();
        },
      };
      Promise.resolve(source.start?.(this.#controller)).then(
        () => {
          this.#started = true;
          this.#pull();
        },
        (error) => this.#fail(error),
      );
    }

    get locked() {
      return this.#locked;
    }

    getReader() {
      if (this.#locked) throw new TypeError("ReadableStream is locked");
      this.#locked = true;
      let active = true;
      const stream = this;
      const inactive = () =>
        Promise.reject(new TypeError("Reader was released"));
      return {
        read: () => (active ? this.#read() : inactive()),
        cancel: (reason) => (active ? this.#cancel(reason) : inactive()),
        releaseLock: () => {
          if (!active) return;
          active = false;
          this.#locked = false;
          const pending = this.#readRequests.splice(0);
          for (const request of pending)
            request.reject(new TypeError("Reader was released"));
        },
        get closed() {
          return active ? stream.#closed : inactive();
        },
        [Symbol.toStringTag]: "ReadableStreamDefaultReader",
      };
    }

    cancel(reason) {
      if (this.#locked)
        return Promise.reject(new TypeError("ReadableStream is locked"));
      return this.#cancel(reason);
    }

    tee() {
      const reader = this.getReader();
      const controllers = new Set();
      const branch = () => {
        let controller;
        return new ReadableStream({
          start: (value) => {
            controller = value;
            controllers.add(value);
          },
          pull: async () => {
            const { value, done } = await reader.read();
            for (const target of controllers) {
              if (done) target.close();
              else target.enqueue(value);
            }
            if (done) controllers.clear();
          },
          cancel: (reason) => {
            controllers.delete(controller);
            return controllers.size ? undefined : reader.cancel(reason);
          },
        });
      };
      return [branch(), branch()];
    }

    async *[Symbol.asyncIterator]() {
      const reader = this.getReader();
      try {
        for (;;) {
          const { value, done } = await reader.read();
          if (done) return;
          yield value;
        }
      } finally {
        reader.releaseLock();
      }
    }

    #desiredSize() {
      if (this.#state === "errored") return null;
      return this.#state === "closed"
        ? 0
        : this.#highWaterMark - this.#queue.length;
    }

    #enqueue(chunk) {
      if (this.#closeRequested || this.#state !== "readable")
        throw new TypeError("Cannot enqueue into a closed stream");
      const request = this.#readRequests.shift();
      if (request) request.resolve(readResult(chunk, false));
      else this.#queue.push(chunk);
      this.#pull();
    }

    #requestClose() {
      if (this.#closeRequested || this.#state !== "readable")
        throw new TypeError("Cannot close the stream");
      this.#closeRequested = true;
      if (!this.#queue.length) this.#finish();
    }

    #finish() {
      this.#state = "closed";
      for (const request of this.#readRequests.splice(0))
        request.resolve(readResult(undefined, true));
      this.#settleClosed.resolve();
    }

    #fail(reason) {
      if (this.#state !== "readable") return;
      this.#state = "errored";
      this.#storedError = reason;
      this.#queue = [];
      for (const request of this.#readRequests.splice(0))
        request.reject(reason);
      this.#settleClosed.reject(reason);
    }

    #pull() {
      if (!this.#started || this.#closeRequested || this.#state !== "readable")
        return;
      if (!this.#readRequests.length && this.#desiredSize() <= 0) return;
      if (this.#pulling) {
        this.#pullAgain = true;
        return;
      }
      this.#pulling = true;
      Promise.resolve(this.#source.pull?.(this.#controller)).then(
        () => {
          this.#pulling = false;
          if (!this.#pullAgain) return;
          this.#pullAgain = false;
          this.#pull();
        },
        (error) => this.#fail(error),
      );
    }

    #read() {
      if (this.#queue.length) {
        const chunk = this.#queue.shift();
        if (this.#closeRequested && !this.#queue.length) this.#finish();
        else this.#pull();
        return Promise.resolve(readResult(chunk, false));
      }
      if (this.#state === "closed")
        return Promise.resolve(readResult(undefined, true));
      if (this.#state === "errored") return Promise.reject(this.#storedError);
      return new Promise((resolve, reject) => {
        this.#readRequests.push({ resolve, reject });
        this.#pull();
      });
    }

    #cancel(reason) {
      if (this.#state === "errored") return Promise.reject(this.#storedError);
      if (this.#state === "readable") {
        this.#queue = [];
        this.#finish();
      }
      return Promise.resolve(this.#source.cancel?.(reason)).then(
        () => undefined,
      );
    }
  }

  globalThis.ReadableStream = ReadableStream;
})();

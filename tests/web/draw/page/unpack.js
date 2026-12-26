const lost = (name) =>
  new Error(`The file ${name} could not be loaded. Look at your connection and load the page again.`);
const broken = (name) => new Error(`The file ${name} is not the right one. Load the page again.`);
const loaded = async (name) => {
  const answer = await fetch(new URL(name, import.meta.url)).catch(() => null);
  if (!answer?.ok) throw lost(name);
  return answer;
};
let tool;

const opened = async () => {
  const body = (await loaded("unpack.bin")).body.pipeThrough(new DecompressionStream("gzip"));
  const bytes = await new Response(body).arrayBuffer().catch(() => { throw broken("unpack.bin"); });
  return (await WebAssembly.instantiate(bytes)).instance.exports;
};
const flowing = (from, name, skald, more) => {
  const one = skald.begin();
  const next = async () => {
    for (;;) {
      const { done, value } = await from.read().catch(() => { throw lost(name); });
      if (done && skald.whole(one)) return null;
      if (done) throw broken(name);
      more(value.length);
      const room = skald.room(one, value.length);
      new Uint8Array(skald.memory.buffer, room, value.length).set(value);
      const size = skald.unpack(one);
      if (size < 0) throw broken(name);
      if (size) return new Uint8Array(skald.memory.buffer, skald.made(one), size).slice();
    }
  };
  return next;
};
export class Unpacked {
  constructor(name, type, tell = () => {}) {
    [this.name, this.type, this.tell, this.sum] = [name, type, tell, 0];
    this.answer = this.open();
    this.answer.catch((error) => { this.wrong = error; });
  }
  async open() {
    tool ??= opened();
    const [skald, answer] = await Promise.all([tool, loaded(this.name)]);
    const all = Number(answer.headers.get("Content-Length")) || 0;
    const more = (size) => {
      this.sum += size;
      this.tell(Math.min(this.sum, all), all);
    };
    const next = flowing(answer.body.getReader(), this.name, skald, more);
    const pull = async (to) => {
      try {
        const part = await next();
        if (part) to.enqueue(part);
        else to.close();
      } catch (error) {
        this.wrong = error;
        throw error;
      }
    };
    return new Response(new ReadableStream({ pull }), { headers: { "Content-Type": this.type } });
  }
}

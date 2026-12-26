import { Packs } from "./packs.js";
import { Saves } from "./saves.js";
import { Unpacked } from "./unpack.js";

const SMALL = [480, 270];
const LATE = 250;
const EVERY = 1000;
const part = (id) => document.getElementById(id);
const say = (text) => {
  part("said").textContent = text ?? "";
  part("told").hidden = !text;
};

export const listed = document.documentElement.dataset.game;

export class Home {
  static async open() {
    const [bar, sums] = [part("bar"), {}];
    const tell = (what) => (...sum) => {
      sums[what] = sum;
      const [done, all] = [0, 1].map((k) => Object.values(sums).reduce((n, one) => n + one[k], 0));
      if (all) bar.value = done / all;
    };
    const program = new Unpacked("program.bin", "application/wasm", tell("program"));
    const shaders = new Unpacked("shaders.bin", "application/json");
    const packs = await Packs.open(new URL(listed, document.baseURI), tell("packs"));
    packs.begin();
    return Object.assign(new Home(packs, await Saves.open(packs.game.saves, say)), { program, shaders });
  }
  constructor(packs, saves) {
    [this.packs, this.saves, this.scene, this.since, this.loading, this.kept] =
      [packs, saves, undefined, 0, null, 0];
    saves.tell = () => this.show();
  }
  show() {
    say(this.loading ?? this.saves.problem);
  }
  async give(skald) {
    this.saves.give(skald);
    await this.packs.give(skald);
    part("bar").hidden = true;
  }
  ready() {
    const [note, keep, bring, file] = ["note", "keep", "bring", "file"].map(part);
    note.hidden = true;
    part("saves").hidden = !this.saves.mine && !this.saves.files.size;
    keep.disabled = !this.saves.files.size;
    bring.disabled = !this.saves.mine;
    keep.onclick = () => this.saves.to_file();
    bring.onclick = () => file.click();
    file.onchange = async () => {
      try {
        await this.saves.from_file(file.files[0]);
        location.reload();
      } catch (error) {
        say(error.message);
      }
      file.value = "";
    };
  }
  begin(skald, stage) {
    this.stage = stage;
    part("rescue").onclick = () => {
      stage.keep();
      this.saves.to_file();
      part("canvas").focus();
    };
    this.packs.later(skald).catch((error) => { this.lost = error; });
    const keep = () => { if (document.hidden) stage.keep(); };
    document.addEventListener("visibilitychange", keep);
    addEventListener("pagehide", () => stage.keep());
  }
  tend(canvas) {
    if (performance.now() - this.kept > EVERY) {
      this.stage.keep();
      this.kept = performance.now();
    }
    const scene = this.stage.lacks();
    if (scene !== this.scene) {
      [this.scene, this.since] = [scene, performance.now()];
      if (scene) this.packs.want(scene);
    }
    if (scene && this.lost) throw this.lost;
    const late = scene && this.stage.waits() && performance.now() - this.since > LATE;
    const loading = late ? this.packs.trouble(scene) ?? "Loading …" : null;
    if (loading !== this.loading) {
      this.loading = loading;
      this.show();
    }
    part("rescue").hidden = Boolean(loading) || !this.saves.problem || !this.saves.files.size;
    const slot = this.stage.wants_picture();
    if (slot !== undefined) this.stage.picture(slot, this.small(canvas));
  }
  small(canvas) {
    const own = new OffscreenCanvas(...SMALL).getContext("2d");
    own.drawImage(canvas, 0, 0, ...SMALL);
    return new Uint8Array(own.getImageData(0, 0, ...SMALL).data.buffer);
  }
}

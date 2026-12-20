import { device, toAppError, type AppError, type DeviceState, type ModeDto } from '../ipc/device';

/** A write that never reports back (unplugged mid-switch) must not lock the window forever. */
const APPLY_TIMEOUT_MS = 15_000;

export class DeviceStore {
  state = $state<DeviceState | null>(null);
  autostart = $state(false);
  /** The mode being written to the keyboard; the window is locked until it is confirmed. */
  applying = $state<ModeDto | null>(null);
  /** A read that changes nothing would otherwise give no sign that it happened. */
  refreshing = $state(false);
  error = $state<AppError | null>(null);
  #retry: (() => Promise<void>) | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;

  async init(): Promise<void> {
    await device.onState((s) => {
      this.state = s;
      this.refreshing = false;
      if (this.applying && (s.mode === this.applying || s.problem || !s.link)) this.#done();
    });
    await this.#call(async () => {
      this.state = await device.getState();
      this.autostart = await device.getAutostart();
    });
  }

  setTarget = (mode: ModeDto) => {
    const s = this.state;
    if (s?.autoEnabled && s.link && s.mode !== mode) this.#begin(mode);
    return this.#call(async () => {
      this.state = await device.setTarget(mode);
    });
  };

  setAuto = (enabled: boolean) => {
    const s = this.state;
    if (enabled && s?.link && s.mode !== s.target) this.#begin(s.target);
    return this.#call(async () => {
      this.state = await device.setAuto(enabled);
    });
  };

  switchNow = (mode: ModeDto) => {
    this.#begin(mode);
    return this.#call(() => device.switchNow(mode));
  };

  setAutostart = (enabled: boolean) =>
    this.#call(async () => {
      this.autostart = await device.setAutostart(enabled);
    });

  refresh = () => {
    this.refreshing = true;
    setTimeout(() => (this.refreshing = false), APPLY_TIMEOUT_MS);
    return this.#call(() => device.refresh());
  };

  dismiss = () => {
    this.error = null;
  };

  retry = () => this.#retry?.() ?? Promise.resolve();

  #begin(mode: ModeDto): void {
    this.applying = mode;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.#done(), APPLY_TIMEOUT_MS);
  }

  #done(): void {
    this.applying = null;
    clearTimeout(this.#timer);
  }

  async #call(action: () => Promise<unknown>): Promise<void> {
    const run = async () => {
      this.error = null;
      try {
        await action();
      } catch (e) {
        this.error = toAppError(e);
        this.refreshing = false;
        this.#done();
      }
    };
    this.#retry = run;
    await run();
  }
}

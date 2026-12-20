import { device, toAppError, type AppError, type DeviceState, type ModeDto } from '../ipc/device';

type Action = () => Promise<unknown>;

export class DeviceStore {
  state = $state<DeviceState | null>(null);
  autostart = $state(false);
  busy = $state(false);
  error = $state<AppError | null>(null);
  #lastAction: Action | null = null;

  async init(): Promise<void> {
    await device.onState((s) => {
      this.state = s;
      this.busy = false;
    });
    await this.#run(async () => {
      this.state = await device.getState();
      this.autostart = await device.getAutostart();
    });
  }

  setTarget = (mode: ModeDto) =>
    this.#run(async () => {
      this.state = await device.setTarget(mode);
    });

  setAuto = (enabled: boolean) =>
    this.#run(async () => {
      this.state = await device.setAuto(enabled);
    });

  setAutostart = (enabled: boolean) =>
    this.#run(async () => {
      this.autostart = await device.setAutostart(enabled);
    });

  /** The device's verified answer clears `busy` when it arrives as an event. */
  switchNow = (mode: ModeDto) => this.#run(() => device.switchNow(mode), true);

  refresh = () => this.#run(() => device.refresh(), true);

  retry = () => (this.#lastAction ? this.#run(this.#lastAction) : Promise.resolve());

  async #run(action: Action, waitForDevice = false): Promise<void> {
    this.#lastAction = action;
    this.error = null;
    this.busy = true;
    try {
      await action();
      if (!waitForDevice) this.busy = false;
    } catch (e) {
      this.error = toAppError(e);
      this.busy = false;
    }
  }
}

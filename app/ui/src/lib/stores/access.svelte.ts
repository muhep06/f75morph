import { device, type InputAccess } from '../ipc/device';

/** The system settings page gives no callback, so a pending grant is noticed by polling. */
const POLL_MS = 1500;

/**
 * Tracks macOS Input Monitoring. A grant only takes effect in a new process, so once it
 * arrives the window offers a restart instead of carrying on.
 */
export class AccessStore {
  /** `null` until the first answer, so the window never flashes the wrong screen. */
  atStart = $state<InputAccess | null>(null);
  now = $state<InputAccess | null>(null);
  asked = $state(false);
  #timer: ReturnType<typeof setInterval> | undefined;

  async init(): Promise<void> {
    const access = await device.inputAccess();
    this.atStart = access;
    this.now = access;
    if (access !== 'granted') this.#timer = setInterval(() => void this.#poll(), POLL_MS);
  }

  get blocked(): boolean {
    return this.atStart !== null && this.atStart !== 'granted';
  }

  request = async () => {
    this.asked = true;
    this.now = await device.requestInputAccess();
  };

  restart = () => device.restart();

  async #poll(): Promise<void> {
    this.now = await device.inputAccess();
    if (this.now === 'granted') clearInterval(this.#timer);
  }
}

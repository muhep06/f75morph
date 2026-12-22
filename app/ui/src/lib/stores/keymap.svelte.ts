import { device, toAppError, type AppError, type KeyMappingDto } from '../ipc/device';

/** The macOS key mapping. `mapping` stays `null` where the system cannot remap keys. */
export class KeyMapStore {
  mapping = $state<KeyMappingDto | null>(null);
  /** Set while a change is applied; shown as applied only once the system took it. */
  saving = $state(false);
  error = $state<AppError | null>(null);
  #last: KeyMappingDto | null = null;

  async init(): Promise<void> {
    try {
      this.mapping = await device.getKeyMapping();
    } catch (e) {
      this.error = toAppError(e);
    }
  }

  update = async (next: KeyMappingDto): Promise<void> => {
    this.#last = next;
    this.saving = true;
    this.error = null;
    try {
      this.mapping = await device.setKeyMapping(next);
    } catch (e) {
      this.error = toAppError(e);
    } finally {
      this.saving = false;
    }
  };

  retry = () => (this.#last ? this.update(this.#last) : Promise.resolve());

  dismiss = () => {
    this.error = null;
  };
}

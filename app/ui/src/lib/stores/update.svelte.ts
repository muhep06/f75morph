import { device, toAppError, type AppError, type UpdateInfo } from '../ipc/device';

/** A newer release found by the app's periodic check; installing restarts the app. */
export class UpdateStore {
  update = $state<UpdateInfo | null>(null);
  installing = $state(false);
  error = $state<AppError | null>(null);

  async init(): Promise<void> {
    await device.onUpdate((update) => (this.update = update));
    try {
      this.update = (await device.getUpdate()) ?? this.update;
    } catch (e) {
      this.error = toAppError(e);
    }
  }

  install = async (): Promise<void> => {
    this.installing = true;
    this.error = null;
    try {
      await device.installUpdate();
    } catch (e) {
      this.error = toAppError(e);
      this.installing = false;
    }
  };

  dismiss = () => {
    this.error = null;
  };
}

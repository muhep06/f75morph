import type { UnlistenFn } from '@tauri-apps/api/event';
import {
  commands,
  events,
  type AppError,
  type DeviceState_Serialize as DeviceState,
  type InputAccess,
  type KeyDto,
  type KeyMappingDto,
  type ModeDto,
  type UpdateInfo,
} from './bindings';

export type { AppError, DeviceState, InputAccess, KeyDto, KeyMappingDto, ModeDto, UpdateInfo };
export type { LinkDto, Problem } from './bindings';

function isAppError(value: unknown): value is AppError {
  return typeof value === 'object' && value !== null && 'code' in value && 'message' in value;
}

/** Every rejected call surfaces as an `AppError`, including framework-level failures. */
export function toAppError(value: unknown): AppError {
  if (isAppError(value)) return value;
  return { code: 'workerStopped', message: String(value) };
}

export const device = {
  getState: (): Promise<DeviceState> => commands.getState(),
  setTarget: (mode: ModeDto): Promise<DeviceState> => commands.setTarget(mode),
  setAuto: (enabled: boolean): Promise<DeviceState> => commands.setAuto(enabled),
  switchNow: (mode: ModeDto): Promise<null> => commands.switchNow(mode),
  refresh: (): Promise<null> => commands.refresh(),
  getAutostart: (): Promise<boolean> => commands.getAutostart(),
  setAutostart: (enabled: boolean): Promise<boolean> => commands.setAutostart(enabled),
  getKeyMapping: (): Promise<KeyMappingDto | null> => commands.getKeyMapping(),
  setKeyMapping: (mapping: KeyMappingDto): Promise<KeyMappingDto> =>
    commands.setKeyMapping(mapping),
  inputAccess: (): Promise<InputAccess> => commands.inputAccess(),
  requestInputAccess: (): Promise<InputAccess> => commands.requestInputAccess(),
  restart: (): Promise<void> => commands.restartApp(),
  getUpdate: (): Promise<UpdateInfo | null> => commands.getUpdate(),
  installUpdate: (): Promise<null> => commands.installUpdate(),
  onUpdate: (handler: (update: UpdateInfo) => void): Promise<UnlistenFn> =>
    events.updateInfo.listen((event) => handler(event.payload)),
  onState: (handler: (state: DeviceState) => void): Promise<UnlistenFn> =>
    events.deviceState.listen((event) => handler(event.payload as DeviceState)),
};

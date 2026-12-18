import { invoke } from '@tauri-apps/api/core';
import type { User } from './wire';

/** Comandos do app desktop (`apps/desktop/src-tauri/src/lib.rs`). Só existem dentro do Tauri. */

export type LocalServer = { url: string; token: string; user: User };
export type Room = { addresses: { network: string; url: string }[] };

export const startLocalServer = (): Promise<LocalServer> => invoke<LocalServer>('local_server');
export const openRoom = (): Promise<Room> => invoke<Room>('open_room');
export const currentRoom = (): Promise<Room | null> => invoke<Room | null>('current_room');

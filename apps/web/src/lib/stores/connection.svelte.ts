export type ConnectionStatus = 'online' | 'reconnecting' | 'offline';

class Connection {
  status = $state<ConnectionStatus>('offline');
}

export const connection = new Connection();

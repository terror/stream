import { PropsWithChildren, createContext, useEffect, useState } from 'react';

import { fetchClient } from '../lib/fetchClient';
import { StoredUser } from '../lib/types';

export const AuthContext = createContext<StoredUser | undefined>(undefined);

export const AuthProvider = ({ children }: PropsWithChildren<any>) => {
  const [user, setUser] = useState<StoredUser | undefined>(undefined);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    fetchClient
      .deserialize<StoredUser>('GET', '/user', { credentials: 'include' })
      .then((data) => setUser(data))
      .catch((err) => console.error(err))
      .finally(() => setLoading(false));
  }, []);

  return (
    <AuthContext.Provider value={user}>
      {!loading && children}
    </AuthContext.Provider>
  );
};

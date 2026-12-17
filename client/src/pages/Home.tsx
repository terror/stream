import { useSearchParams } from 'react-router';

import { Layout } from '../components/Layout';
import { Stream } from '../components/Stream';

export const Home = () => {
  const [searchParams] = useSearchParams();

  return (
    <Layout>
      <Stream q={decodeURIComponent(searchParams.get('q') || '')} />
    </Layout>
  );
};

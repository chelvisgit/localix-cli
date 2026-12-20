import { Closing } from './components/Closing';
import { Editors } from './components/Editors';
import { Footer } from './components/Footer';
import { Hero } from './components/Hero';
import { Loop } from './components/Loop';
import { Nav } from './components/Nav';
import { Related } from './components/Related';

export function App() {
  return (
    <>
      <Nav />
      <main id="main">
        <Hero />
        <Editors />
        <Loop />
        <Related />
        <Closing />
      </main>
      <Footer />
    </>
  );
}

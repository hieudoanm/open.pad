import type { NextPage } from 'next';
import { Download } from '@/components/Download';
import { Features } from '@/components/Features';
import { Hero } from '@/components/Hero';
import { HowItWorks } from '@/components/HowItWorks';
import { Navbar } from '@/components/Navbar';

const Home: NextPage = () => (
  <main>
    <Navbar />
    <Hero />
    <Features />
    <HowItWorks />
    <Download />
  </main>
);

export default Home;

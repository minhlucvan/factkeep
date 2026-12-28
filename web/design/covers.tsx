import type { ReactNode } from "react";

/** A picture above a page, by the word that the page has for it. */
export const COVERS = ["shelf", "field", "stripes", "sea", "dots"] as const;
export type CoverName = (typeof COVERS)[number];
export const isCover = (word: string | null | undefined): word is CoverName => COVERS.some((one) => one === word);

const upTo = (many: number): number[] => Array.from({ length: many }, (_, at) => at);

const Bottle = ({ x }: { x: number }) => (
  <>
    <path fill="#fffdf5" stroke="#23211e" strokeWidth="2.500" d={`M${x + 9} 48h16v22l9 17v63H${x}V87l9-17z`} />
    <path fill="#1f5fbf" d={`M${x + 7} 40h20v11H${x + 7}z`} />
  </>
);
const Jar = ({ x, fill, high }: { x: number; fill: string; high: number }) => (
  <>
    <path fill={fill} d={`M${x} ${150 - high}h44v${high}h-44z`} />
    <path fill="#23211e" d={`M${x - 3} ${142 - high}h50v11h-50z`} />
    <path fill="#fff" opacity=".85" d={`M${x} ${174 - high}h44v20h-44z`} />
  </>
);
const JARS = ["#d9482b", "#e58a1f", "#1c7a74", "#c4577f"];

const DRAWN: Record<CoverName, { shows: string; parts: ReactNode }> = {
  shelf: {
    shows: "A shelf with bottles and jars",
    parts: (
      <>
        <path fill="#f6c945" d="M0 0h1000v190H0z" />
        <circle cx="850" cy="60" r="92" fill="#fbe08a" />
        {upTo(11).map((at) => (at % 3 ? <Jar key={at} x={30 + at * 90} fill={JARS[at % 4] as string} high={58 + (at % 4) * 9} /> : <Bottle key={at} x={34 + at * 90} />))}
        <path fill="#8a4b2a" d="M0 150h1000v15H0z" />
        <path fill="#6e3a20" d="M0 165h1000v25H0z" />
      </>
    ),
  },
  field: {
    shows: "Green hills",
    parts: (
      <>
        <path fill="#bfe3ee" d="M0 0h1000v190H0z" />
        <circle cx="790" cy="62" r="36" fill="#f6c945" />
        <path fill="#8fc27a" d="M0 120q250-70 520-10t480-20v100H0z" />
        <path fill="#4d9a57" d="M0 155q300-50 600 0t400-15v50H0z" />
      </>
    ),
  },
  stripes: {
    shows: "Stripes",
    parts: (
      <>
        <path fill="#d9482b" d="M0 0h1000v190H0z" />
        {upTo(10).map((at) => (
          <path key={at} fill="#fff4e2" d={`M${at * 100} 0h50v190h-50z`} />
        ))}
      </>
    ),
  },
  sea: {
    shows: "Waves",
    parts: (
      <>
        <path fill="#1f5fbf" d="M0 0h1000v190H0z" />
        <path fill="#5d9be8" d="M0 90q125-40 250 0t250 0 250 0 250 0v100H0z" />
        <path fill="#dbe8f8" d="M0 140q125-30 250 0t250 0 250 0 250 0v50H0z" />
      </>
    ),
  },
  dots: {
    shows: "Dots",
    parts: (
      <>
        <path fill="#f8c9d8" d="M0 0h1000v190H0z" />
        {upTo(60).map((at) => {
          const row = Math.floor(at / 20);
          return <circle key={at} cx={(at % 20) * 52 + (row % 2) * 26} cy={row * 62 + 32} r="13" fill="#c4577f" />;
        })}
      </>
    ),
  },
};

/** The picture. In a menu it is small, and its name is said beside it. */
export function CoverPicture({ name, isSmall = false }: { name: CoverName; isSmall?: boolean }) {
  const { shows, parts } = DRAWN[name];
  return (
    <svg className="c" viewBox="0 0 1000 190" preserveAspectRatio="xMidYMid slice" {...(isSmall ? { width: 225, height: 44, "aria-hidden": true } : { role: "img", "aria-label": shows })}>
      {parts}
    </svg>
  );
}

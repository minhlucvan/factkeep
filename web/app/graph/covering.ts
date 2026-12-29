/** With less room the panel lies below the drawing. The styles have the same number. */
export const NARROW = 720;

/** What the boxes cover of the drawing, so that what matters is drawn beside them. The sizes stand in the styles too. */
export const coveredBy = ({ hasBox, hasPanel, isTrace }: { hasBox: boolean; hasPanel: boolean; isTrace: boolean }, width: number, height: number) => {
  if (width <= NARROW) return { left: 14, right: 14, below: !hasPanel ? 44 : isTrace ? height * 0.36 + 12 : height * 0.52 };
  return { left: hasBox ? 235 : 14, right: !hasPanel ? 14 : 25 + (isTrace ? Math.min(330, width * 0.34) : 330), below: 44 };
};

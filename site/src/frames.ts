/** Mean brightness of the first 24 infrared frames after switching the light on, Yoga Pro 7 14IRH8, 27 December 2026. */
export const FRAMES = [
    5.1, 8.2, 1.6, 10.1, 1.6, 13.8, 2.0, 18.6, 2.5, 19.6, 2.8, 20.3, 3.0, 21.0, 3.3, 22.0, 3.5, 22.0, 3.7, 21.7, 3.7,
    22.0, 3.8, 22.2,
];
export const PEAK = Math.max(...FRAMES);
/** The light came on for every second frame. */
export const isLit = (index: number) => index % 2 === 1;

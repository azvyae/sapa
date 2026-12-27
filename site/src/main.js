import { gsap } from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { ios } from "./motion/ios.js";
import { presets, project, settleTime, springAt } from "./motion/smooth.js";
import { createSpringValue, createVelocityTracker } from "./motion/web.js";

gsap.registerPlugin(ScrollTrigger);
const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => [...root.querySelectorAll(selector)];
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const ticker = gsap.ticker;
const clamp = (x, low, high) => Math.min(high, Math.max(low, x));

/** A spring as a GSAP ease, for moves nobody can grab. */
const spring = (s) => {
    const duration = settleTime(s, 0, 1, 0, 0.001);
    return { duration, ease: (p) => springAt(s, 0, 1, 0, p * duration).x };
};

// Copy buttons -----------------------------------------------------------------
for (const button of $$("[data-copy]")) {
    const label = button.textContent;
    let timer;
    button.addEventListener("click", async () => {
        await navigator.clipboard.writeText(button.dataset.copy);
        button.textContent = button.dataset.done;
        clearTimeout(timer);
        timer = setTimeout(() => (button.textContent = label), 1600);
    });
}

// Device search ------------------------------------------------------------------
const find = $("#find");
find?.addEventListener("input", () => {
    const words = find.value.toLowerCase().split(/\s+/).filter(Boolean);
    let shown = 0;
    for (const row of $$("tr[data-name]")) {
        row.hidden = !words.every((word) => row.dataset.name.includes(word));
        shown += !row.hidden;
    }
    $(".none").hidden = shown > 0;
    $(".found table").hidden = !shown;
});

// The hero: the pointer is an infrared lamp -------------------------------------------
function lamp(scene) {
    const bright = $(".bright", scene);
    const ring = $(".ring", scene);
    const [lockArt, helloArt] = [$(".lock", scene), $(".hello", scene)];
    let box, face, radius;
    let found = false;
    const measure = () => {
        box = { w: scene.clientWidth, h: scene.clientHeight };
        const scale = Math.max(box.w / 900, box.h / 800);
        face = { x: box.w / 2, y: box.h / 2 + (367 - 400) * scale };
        radius = 262 * scale;
        ring.style.width = ring.style.height = `${radius * 2}px`;
    };
    measure();

    const lock = createSpringValue(
        0,
        (p) => {
            lockArt.style.opacity = helloArt.style.opacity = clamp(p, 0, 1);
            lockArt.style.transform = `scale(${1.32 - 0.32 * p})`;
            helloArt.style.transform = `translateY(${(1 - p) * 46}px)`;
        },
        { epsilon: 0.001, ticker },
    );
    const wave = gsap.timeline({ paused: true, defaults: { ease: "sine.inOut" } });
    wave.to(scene, { "--blink": 0.08, duration: 0.09, repeat: 1, yoyo: true }, 0.1);
    for (const [i, turn] of [-13, 9, -12, 8, 0].entries())
        wave.to(scene, { "--wave": `${turn}deg`, duration: i ? 0.3 : 0.24 }, i ? ">" : 0.05);

    const draw = () => {
        bright.style.clipPath = `circle(${radius}px at ${x.x}px ${y.x}px)`;
        ring.style.transform = `translate3d(${x.x - radius}px, ${y.x - radius}px, 0)`;
        const near = Math.hypot(x.x - face.x, y.x - face.y) < radius * (found ? 0.62 : 0.5);
        if (near === found) return;
        found = near;
        lock.to(near ? 1 : 0, { spring: near ? ios.popoverIn : ios.popoverOut });
        if (near && !calm.matches) wave.restart();
    };
    let y = { x: box.h * 0.95 };
    let x = { x: box.w * 1.1 };
    x = createSpringValue(x.x, (v) => ((x.x = v), draw()), { ticker });
    y = createSpringValue(y.x, (v) => ((y.x = v), draw()), { viewport: () => box.h, ticker });
    const go = (px, py, s) => {
        x.to(px, { spring: s });
        y.to(py, { spring: s });
    };
    const home = () => go(face.x, face.y, { response: 0.95, dampingRatio: 0.9 });

    // A light in the hand lags a touch behind it and carries its speed.
    const follow = (event) => {
        const at = scene.getBoundingClientRect();
        go(event.clientX - at.left, event.clientY - at.top, { response: 0.3, dampingRatio: 0.82 });
        scene.classList.add("moved");
    };
    scene.addEventListener("pointermove", follow);
    scene.addEventListener("pointerdown", follow);
    for (const end of ["pointerleave", "pointercancel"]) scene.addEventListener(end, home);
    new ResizeObserver(() => {
        measure();
        if (!scene.matches(":hover")) {
            x.set(face.x);
            y.set(face.y);
        }
    }).observe(scene);
    requestAnimationFrame(() => {
        // The observer reports once at the start; begin the sweep after it.
        requestAnimationFrame(() => {
            if (calm.matches) return home();
            x.set(box.w * 1.05);
            y.set(box.h * 0.9);
            home();
        });
    });
}

// The laptop that shows what the chosen row is about ------------------------------------
const STAY = 4.6;
function tour(root) {
    const rows = $$("li button", root);
    const shots = $$(".shot", root);
    const cam = $(".cam", root);
    let now = 0;
    let side = 1;
    let checking;

    const push = createSpringValue(
        1,
        (p) => {
            const [next, old] = [shots[now], shots.find((s) => s.classList.contains("old"))];
            next.style.transform = `translate3d(0, ${side * (1 - p) * 100}%, 0)`;
            if (old) old.style.transform = `translate3d(0, ${-side * p * 30}%, 0)`;
        },
        { epsilon: 0.001, ticker },
    );

    /** The camera light blinks, the face is known, and the screen opens in its own way. */
    const check = (i) => {
        checking?.kill();
        const [before, after] = [$(".before", shots[i]), $(".after", shots[i])];
        if (calm.matches) return gsap.set(before, { autoAlpha: 0 });
        gsap.set(before, { autoAlpha: 1, yPercent: 0 });
        gsap.set(cam, { "--led": 0 });
        checking = gsap.timeline({ delay: 0.45 });
        checking.to(cam, { "--led": 1, duration: 0.01, repeat: 5, repeatDelay: 0.2, yoyo: true });
        if (i < 2) checking.to(before, { yPercent: -102, ...spring(ios.sheet) }, ">0.1");
        else if (i === 2) checking.set(before, { autoAlpha: 0 }, ">0.1");
        else checking.to(before, { autoAlpha: 0, duration: 0.22, ease: "none" }, ">0.1");
        if (i === 4) checking.from($("span", after), { scale: 0.7, ...spring(presets.bouncy) }, "<");
    };
    const show = (i) => {
        if (i === now) return check(i);
        for (const s of shots) s.classList.remove("old");
        shots[now].classList.replace("now", "old");
        rows[now].removeAttribute("aria-current");
        rows[now].style.setProperty("--t", 0);
        side = i > now ? 1 : -1;
        now = i;
        shots[i].classList.add("now");
        rows[i].setAttribute("aria-current", "true");
        push.set(0);
        push.to(1, {
            spring: ios.push,
            onRest: () => {
                for (const s of shots) s.classList.remove("old");
            },
        });
        check(i);
    };

    // It goes on by itself while someone looks, until they choose a row or pause it.
    let clock;
    let wanted = !calm.matches;
    let seen = false;
    const run = () => {
        clock?.kill();
        clock = gsap.fromTo(rows[now], { "--t": 0 }, { "--t": 1, duration: STAY, ease: "none", onComplete: next });
        settle();
    };
    const next = () => {
        show((now + 1) % rows.length);
        run();
    };
    const pause = document.createElement("button");
    pause.type = "button";
    pause.className = "pause";
    const settle = () => {
        pause.textContent = wanted ? root.dataset.pause : root.dataset.play;
        clock?.paused(!wanted || !seen);
    };
    pause.addEventListener("click", () => {
        wanted = !wanted;
        settle();
    });
    $("ol", root).after(pause);
    for (const [i, row] of rows.entries())
        row.addEventListener("click", () => {
            wanted = false;
            show(i);
            clock?.kill();
            clock = gsap.fromTo(row, { "--t": 0 }, { "--t": 1, duration: STAY, ease: "none", onComplete: next, paused: true });
            row.style.setProperty("--t", 1);
            settle();
        });
    run();
    let started = false;
    ScrollTrigger.create({
        trigger: root,
        start: "top 75%",
        end: "bottom 20%",
        onToggle: ({ isActive }) => {
            seen = isActive;
            if (isActive && !started) check(now);
            started ||= isActive;
            settle();
        },
    });
}

// The recorded frames: drag through them ----------------------------------------------------
function frames(figure) {
    const plot = $(".plot", figure);
    const bars = $$(".bars i", figure);
    const bright = $(".view .bright", figure);
    const [name, detail] = [$("output b", figure), $("output span", figure)];
    const head = $(".head", figure);
    const words = plot.dataset;
    const speed = createVelocityTracker();
    const last = bars.length - 1;
    let slot = plot.clientWidth / bars.length;
    let now = -1;
    let play;
    const middle = (i) => (i + 0.5) * slot;
    const pick = (i) => {
        if (i === now) return;
        bars[now]?.classList.remove("now");
        now = i;
        const bar = bars[i];
        bar.classList.add("now");
        const text = `${bar.classList.contains("lit") ? words.on : words.off}, ${words.level} ${bar.dataset.v}`;
        bright.style.opacity = getComputedStyle(bar).getPropertyValue("--v");
        name.textContent = `${words.frame} ${i + 1}`;
        detail.textContent = text;
        plot.setAttribute("aria-valuenow", i + 1);
        plot.setAttribute("aria-valuetext", text);
    };
    const at = createSpringValue(
        middle(9),
        (x) => {
            head.style.transform = `translate3d(${x}px, 0, 0)`;
            pick(clamp(Math.round(x / slot - 0.5), 0, last));
        },
        { viewport: () => plot.clientWidth, ticker },
    );
    const limits = () => {
        slot = plot.clientWidth / bars.length;
        [at.min, at.max] = [middle(0), middle(last)];
        at.set(middle(now));
    };
    new ResizeObserver(limits).observe(plot);

    let from = null;
    let held = false;
    const local = (event) => event.clientX - plot.getBoundingClientRect().left;
    plot.addEventListener("pointerdown", (event) => {
        play?.kill();
        plot.setPointerCapture(event.pointerId);
        from = event.clientX;
        speed.reset();
        speed.add(from);
        // On the handle it is held where it is; anywhere else it travels to the finger first.
        held = Math.abs(local(event) - at.x) < 30;
        if (held) at.hold();
        else at.to(clamp(local(event), at.min, at.max), { spring: ios.segment });
    });
    plot.addEventListener("pointermove", (event) => {
        if (from === null) return;
        speed.add(event.clientX);
        if (held) at.drag(event.clientX - from);
        else at.to(clamp(local(event), at.min, at.max), { spring: ios.switchTravel });
    });
    const release = () => {
        if (from === null) return;
        from = null;
        const v = held ? speed.read() : 0;
        const goal = clamp(Math.round(project(at.x, v, 0.99) / slot - 0.5), 0, last);
        if (held) at.to(middle(goal), { fingerVelocity: v, spring: ios.segment });
        else at.to(middle(clamp(Math.round(at.target / slot - 0.5), 0, last)), { spring: ios.segment });
    };
    plot.addEventListener("pointerup", release);
    plot.addEventListener("pointercancel", release);
    plot.addEventListener("keydown", (event) => {
        // From where it is going, so quick presses add up.
        const aim = Math.round(at.target / slot - 0.5);
        const goal = { ArrowLeft: aim - 1, ArrowDown: aim - 1, ArrowRight: aim + 1, ArrowUp: aim + 1, Home: 0, End: last }[event.key];
        if (goal === undefined) return;
        event.preventDefault();
        play?.kill();
        at.to(middle(clamp(goal, 0, last)), { spring: ios.segment });
    });

    if (calm.matches) return;
    ScrollTrigger.create({
        trigger: plot,
        start: "top 82%",
        once: true,
        onEnter: () => {
            gsap.from(bars, { scaleY: 0, stagger: 0.018, ...spring(presets.snappy), clearProps: "transform" });
            // Slow enough that the picture never flashes more than about once a second.
            play = gsap.timeline({ delay: 0.5 });
            for (const [step, i] of [0, 1, 2, 3, 4, 5].entries())
                play.call(() => at.to(middle(i), { spring: ios.segment }), null, step * 0.55);
        },
    });
}

const [scene, laptop, strip] = [$(".scene"), $(".tour"), $(".strip")];
if (scene) lamp(scene);
if (laptop) tour(laptop);
if (strip) frames(strip);
document.fonts.ready.then(() => ScrollTrigger.refresh());

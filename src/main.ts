import './styles.css';
import { button, el } from './dom';
import { about, continueInBrowser, scanHardware, type About, type Scan, type SendError } from './scanner';

const screen = document.querySelector<HTMLElement>('#screen')!;
const footer = document.querySelector<HTMLElement>('#about')!;

let app: About;

function show(title: string, ...content: (Node | string)[]): void {
    const heading = el('h1', { tabIndex: -1 }, title);
    screen.replaceChildren(heading, ...content);
    screen.scrollTop = 0;
    heading.focus();
}

function list(className: string, items: string[]): HTMLUListElement {
    return el('ul', { className }, ...items.map((item) => el('li', {}, item)));
}

function showStart(): void {
    show(
        'Verify your build',
        el('p', {}, 'This program reads the parts in this PC, so Gamesbenched can check them against your build.'),
        el('h2', {}, 'What it reads'),
        list('reads', [
            'Processor name',
            'Graphics card name, hardware IDs and memory size',
            'Motherboard maker and model',
            'Memory modules: size, type, speed, maker and part number',
            'System ID and motherboard serial, only to make an anonymous ID for this PC',
        ]),
        el('h2', {}, 'What it never sends'),
        list('never', [
            'The system ID and serial themselves',
            'Your PC name or Windows username',
            'Your files, drives or power supply, which it does not read at all',
        ]),
        el(
            'div',
            { className: 'actions' },
            button('Scan', scan),
            el('p', { className: 'note' }, 'Nothing is sent yet. You see the result first.'),
        ),
    );
}

async function scan(): Promise<void> {
    show('Reading your parts…', el('p', {}, 'This takes a few seconds.'));

    try {
        showFound(await scanHardware());
    } catch (error) {
        show(
            'The scan did not work',
            el('p', {}, String(error)),
            el('p', {}, 'Nothing was sent.'),
            el('div', { className: 'actions' }, button('Try again', scan)),
        );
    }
}

function showFound(found: Scan): void {
    const parts = el(
        'dl',
        {},
        ...part('Processor', [found.cpu.name]),
        ...part('Graphics', found.gpus.map((gpu) => `${gpu.name}, ${memorySize(gpu.vram_mb)}`)),
        ...part('Motherboard', [`${found.motherboard.manufacturer} ${found.motherboard.product}`]),
        ...part('Memory', found.rams.map(describeModule)),
        ...part('Anonymous PC ID', [found.fingerprint ? `${found.fingerprint.slice(0, 12)}…` : 'None, this PC has no usable ID']),
    );

    show(
        'Parts found',
        parts,
        el(
            'details',
            {},
            el('summary', {}, 'Show exactly what will be sent'),
            el('pre', { tabIndex: 0 }, JSON.stringify(found, null, 2)),
        ),
        el(
            'div',
            { className: 'actions' },
            button('Continue in browser', send),
            button('Scan again', scan, 'secondary'),
            el('p', { className: 'note' }, `Sends these parts to ${app.host} and opens your browser, where you confirm them.`),
        ),
    );
}

function part(name: string, values: string[]): HTMLElement[] {
    return [el('dt', {}, name), ...values.map((value) => el('dd', {}, value))];
}

function memorySize(megabytes: number): string {
    return megabytes >= 1024 ? `${Math.round(megabytes / 1024)} GB` : `${megabytes} MB`;
}

function describeModule(module: Scan['rams'][number]): string {
    const speed = module.configured_speed ?? module.speed;
    const size = [`${module.capacity_gb} GB`, module.type, speed && `${speed} MT/s`];
    const maker = [module.manufacturer, module.part_number];

    return [size, maker]
        .map((words) => words.filter(Boolean).join(' '))
        .filter(Boolean)
        .join(', ');
}

async function send(): Promise<void> {
    show('Sending…', el('p', {}, `Sending your parts to ${app.host}.`));

    try {
        await continueInBrowser();
        showDone();
    } catch (error) {
        showSendError(error as SendError);
    }
}

function showDone(): void {
    show(
        'Continue in your browser',
        el('p', {}, 'Your parts were sent, and a page opened in your browser. Log in there if needed, then confirm your build.'),
        el('p', {}, 'That page works for 1 hour. You can close this program.'),
        el(
            'div',
            { className: 'actions' },
            button('Open the page again', send, 'secondary'),
            button('Scan again', scan, 'secondary'),
        ),
    );
}

type Problem = { title: string; text: string; retry?: string };

function showSendError(error: SendError): void {
    const problems: Record<SendError, Problem> = {
        offline: {
            title: 'No connection',
            text: `${app.host} could not be reached. Check your internet connection, then try again.`,
            retry: 'Try again',
        },
        rate_limited: {
            title: 'Too many scans',
            text: 'Several scans were sent in a short time. Wait a few minutes, then try again.',
            retry: 'Try again',
        },
        outdated: {
            title: 'This scanner is too old',
            text: `Download the newest version from ${app.host}, then scan again.`,
        },
        rejected: {
            title: 'The scan was not accepted',
            text: `${app.host} could not use this scan. Scan again. If it keeps happening, tell us on the website.`,
        },
        unavailable: {
            title: 'Gamesbenched has a problem',
            text: 'The website did not answer as expected. Try again in a few minutes.',
            retry: 'Try again',
        },
        browser: {
            title: 'Your browser did not open',
            text: 'Your parts were sent, but Windows could not open your default browser. Open it yourself, then try again.',
            retry: 'Open the page',
        },
        no_scan: {
            title: 'There is nothing to send',
            text: 'Scan this PC first.',
        },
    };
    const problem = problems[error] ?? problems.unavailable;

    show(
        problem.title,
        el('p', {}, problem.text),
        el(
            'div',
            { className: 'actions' },
            ...(problem.retry ? [button(problem.retry, send)] : []),
            button('Scan again', scan, 'secondary'),
        ),
    );
}

app = await about();
footer.textContent = `Version ${app.version}${app.is_sample ? ' · Sample data, not this computer' : ''}`;
showStart();

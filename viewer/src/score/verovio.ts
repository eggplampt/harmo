/** The parts of the Verovio toolkit that the viewer uses. */
export interface VerovioToolkit {
  setOptions(options: Record<string, unknown>): void;
  loadData(data: string): boolean;
  loadZipDataBase64(data: string): boolean;
  getMEI(): string;
  renderToSVG(page: number): string;
  renderToTimemap(options: Record<string, boolean>): TimemapEntry[];
  getElementAttr(id: string): Record<string, string>;
}

/** What starts at one moment of the score, as Verovio's timemap lists it. */
export interface TimemapEntry {
  /** The time in quarter notes from the start of the score. */
  qstamp: number;
  on?: string[];
  restsOn?: string[];
  measureOn?: string;
}

interface VerovioGlobal {
  module: { calledRun?: boolean; onRuntimeInitialized?: () => void };
  toolkit: new () => VerovioToolkit;
}

const LOAD_TIMEOUT_MS = 30000;

/** Loads Verovio from a script address and returns a toolkit once it is ready to use. */
export function loadVerovio(url: string): Promise<VerovioToolkit> {
  return new Promise((resolve, reject) => {
    const script = document.createElement("script");
    const timer = setTimeout(
      () => reject(new Error("Verovio took too long to load")),
      LOAD_TIMEOUT_MS,
    );
    const finish = (verovio: VerovioGlobal) => {
      clearTimeout(timer);
      resolve(new verovio.toolkit());
    };
    script.src = url;
    script.onerror = () => reject(new Error(`Verovio could not be loaded from ${url}`));
    script.onload = () =>
      whenReady((window as unknown as { verovio?: VerovioGlobal }).verovio, finish, reject);
    document.head.append(script);
  });
}

function whenReady(
  verovio: VerovioGlobal | undefined,
  finish: (verovio: VerovioGlobal) => void,
  reject: (error: Error) => void,
): void {
  if (!verovio) reject(new Error("The script did not define Verovio"));
  else if (verovio.module.calledRun) finish(verovio);
  else verovio.module.onRuntimeInitialized = () => finish(verovio);
}

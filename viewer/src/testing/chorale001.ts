import type { AnalysisDocument } from "../analysisDocument";
import document from "./chorale001.json";

/**
 * The analysis document of Bach's chorale no. 1 (Aus meines Herzens Grunde), as `harmo analyze --json`
 * wrote it, without the rule catalog, the traces and the readings offered by layer.
 */
export const chorale001 = document as unknown as AnalysisDocument;

/**
 * Add the native files to use for local benchmark runs.
 *
 * format is optional. When present, it can be a MIME type or a file extension
 * such as "video/mp4" or "mp4". Omit it to let the plugin infer the type.
 *
 * Paths are read only. Benchmark outputs are written under benchmark/results.
 */


export const BENCHMARK_FILES = [
  {
    name: "5GB File",
    source: "D:/[DUMP]/COMP_MajikSignature_Trailer.mov",
  },
  {
    name: "2GB File",
    source:
      "C:/PROJECT FILES/Majikah/Marketing and Promo/Majik Signature/Hero Trailer/Majikah_MajikSignature_HeroTrailer_v2_4k.mov",
  },
  {
    name: "150 MB",
    source:
      "C:/PROJECT FILES/Majikah/Marketing and Promo/Majik Signature/Reels/1_TrailerCuts/COMP_MajikSignature_Reel_1_UniversalFileSigning.mov",
  },
] as const;


interface SourceFile {
  source: string;
  name: string;
  format?: string;
}
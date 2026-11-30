/**
 * Add the native files to use for local benchmark runs.
 *
 * format is optional. When present, it can be a MIME type or a file extension
 * such as "video/mp4" or "mp4". Omit it to let the plugin infer the type.
 *
 * Paths are read only. Benchmark outputs are written under benchmark/results.
 */
export const BENCHMARK_FILES = [
  // {
  //   source: "D:/Benchmark Files/video-10gb.mp4",
  //   name: "10 gb video",
  //   format: "video/mp4",
  // },
] as const;

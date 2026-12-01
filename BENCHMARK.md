# tauri-plugin-majik-signature-client report

- **Plugin version:** 1.6.0
- **Client version:** 1.6.0
- **Run date (UTC):** 2026-12-01T13:30:42.993512300+00:00
- **Runtime:** tauri-mock-runtime
- **Results:** 250 succeeded, 120 failed or skipped, 370 total

## Run configuration

- **Repetitions:** 5
- **Chunk sizes:** 64.00 KiB, 256.00 KiB, 1.00 MiB, 4.00 MiB, 16.00 MiB, 64.00 MiB
- **Operations:** recommended-config, sign-detached, verify-embedded, verify-detached, sign-embedded, system-profile
- **Plugin recommendation:** 64.00 MiB

## Input inventory

| Name | File | Size | Configured format | MIME passed to plugin |
|---|---|---:|---|---|
| 5GB File | COMP_MajikSignature_Trailer.mov | 4.87 GiB | mov | video/quicktime |
| 2GB File | Majikah_MajikSignature_HeroTrailer_v2_4k.mov | 1.73 GiB | mov | video/quicktime |
| 150 MB | COMP_MajikSignature_Reel_1_UniversalFileSigning.mov | 154.95 MiB | mov | video/quicktime |

## Results by input, operation and chunk size

| Input | Operation | Chunk | Successful runs | Median duration | Median throughput | Peak sampled RSS |
|---|---|---:|---:|---:|---:|---:|
| system | system-profile | n/a | 5/5 | 0.48 ms | n/a | 23.90 MiB |
| system | recommended-config | n/a | 5/5 | 0.52 ms | n/a | 23.90 MiB |
| 5GB File | sign-embedded | 64.00 KiB | 0/5 | n/a | n/a | n/a |
| 5GB File | sign-detached | 64.00 KiB | 5/5 | 7,326.76 ms | 680.33 MiB/s | 26.41 MiB |
| 5GB File | verify-embedded | 64.00 KiB | 0/5 | n/a | n/a | n/a |
| 5GB File | verify-detached | 64.00 KiB | 5/5 | 7,282.39 ms | 684.47 MiB/s | 26.91 MiB |
| 5GB File | sign-embedded | 256.00 KiB | 0/5 | n/a | n/a | n/a |
| 5GB File | sign-detached | 256.00 KiB | 5/5 | 7,043.87 ms | 707.65 MiB/s | 27.55 MiB |
| 5GB File | verify-embedded | 256.00 KiB | 0/5 | n/a | n/a | n/a |
| 5GB File | verify-detached | 256.00 KiB | 5/5 | 7,006.22 ms | 711.45 MiB/s | 27.53 MiB |
| 5GB File | sign-embedded | 1.00 MiB | 0/5 | n/a | n/a | n/a |
| 5GB File | sign-detached | 1.00 MiB | 5/5 | 6,958.17 ms | 716.37 MiB/s | 28.95 MiB |
| 5GB File | verify-embedded | 1.00 MiB | 0/5 | n/a | n/a | n/a |
| 5GB File | verify-detached | 1.00 MiB | 5/5 | 6,949.81 ms | 717.23 MiB/s | 29.03 MiB |
| 5GB File | sign-embedded | 4.00 MiB | 0/5 | n/a | n/a | n/a |
| 5GB File | sign-detached | 4.00 MiB | 5/5 | 7,110.04 ms | 701.07 MiB/s | 32.70 MiB |
| 5GB File | verify-embedded | 4.00 MiB | 0/5 | n/a | n/a | n/a |
| 5GB File | verify-detached | 4.00 MiB | 5/5 | 7,092.16 ms | 702.83 MiB/s | 32.80 MiB |
| 5GB File | sign-embedded | 16.00 MiB | 0/5 | n/a | n/a | n/a |
| 5GB File | sign-detached | 16.00 MiB | 5/5 | 7,720.30 ms | 645.65 MiB/s | 45.35 MiB |
| 5GB File | verify-embedded | 16.00 MiB | 0/5 | n/a | n/a | n/a |
| 5GB File | verify-detached | 16.00 MiB | 5/5 | 7,765.73 ms | 641.87 MiB/s | 45.34 MiB |
| 5GB File | sign-embedded | 64.00 MiB | 0/5 | n/a | n/a | n/a |
| 5GB File | sign-detached | 64.00 MiB | 5/5 | 7,851.66 ms | 634.85 MiB/s | 93.44 MiB |
| 5GB File | verify-embedded | 64.00 MiB | 0/5 | n/a | n/a | n/a |
| 5GB File | verify-detached | 64.00 MiB | 5/5 | 7,919.74 ms | 629.39 MiB/s | 93.44 MiB |
| 2GB File | sign-embedded | 64.00 KiB | 5/5 | 28,708.70 ms | 61.87 MiB/s | 30.54 MiB |
| 2GB File | sign-detached | 64.00 KiB | 5/5 | 2,694.26 ms | 659.26 MiB/s | 30.48 MiB |
| 2GB File | verify-embedded | 64.00 KiB | 5/5 | 2,700.57 ms | 657.73 MiB/s | 30.56 MiB |
| 2GB File | verify-detached | 64.00 KiB | 5/5 | 2,653.85 ms | 669.30 MiB/s | 30.60 MiB |
| 2GB File | sign-embedded | 256.00 KiB | 5/5 | 6,416.78 ms | 276.81 MiB/s | 31.50 MiB |
| 2GB File | sign-detached | 256.00 KiB | 5/5 | 2,599.35 ms | 683.34 MiB/s | 31.48 MiB |
| 2GB File | verify-embedded | 256.00 KiB | 5/5 | 2,549.66 ms | 696.66 MiB/s | 31.55 MiB |
| 2GB File | verify-detached | 256.00 KiB | 5/5 | 2,526.82 ms | 702.95 MiB/s | 31.56 MiB |
| 2GB File | sign-embedded | 1.00 MiB | 5/5 | 5,711.03 ms | 311.02 MiB/s | 33.14 MiB |
| 2GB File | sign-detached | 1.00 MiB | 5/5 | 2,597.48 ms | 683.83 MiB/s | 33.06 MiB |
| 2GB File | verify-embedded | 1.00 MiB | 5/5 | 2,590.90 ms | 685.57 MiB/s | 33.12 MiB |
| 2GB File | verify-detached | 1.00 MiB | 5/5 | 2,574.92 ms | 689.82 MiB/s | 33.09 MiB |
| 2GB File | sign-embedded | 4.00 MiB | 5/5 | 6,365.58 ms | 279.04 MiB/s | 36.82 MiB |
| 2GB File | sign-detached | 4.00 MiB | 5/5 | 2,709.33 ms | 655.60 MiB/s | 36.70 MiB |
| 2GB File | verify-embedded | 4.00 MiB | 5/5 | 2,595.08 ms | 684.47 MiB/s | 36.77 MiB |
| 2GB File | verify-detached | 4.00 MiB | 5/5 | 2,634.64 ms | 674.18 MiB/s | 36.86 MiB |
| 2GB File | sign-embedded | 16.00 MiB | 5/5 | 6,701.48 ms | 265.05 MiB/s | 49.20 MiB |
| 2GB File | sign-detached | 16.00 MiB | 5/5 | 2,903.08 ms | 611.84 MiB/s | 49.12 MiB |
| 2GB File | verify-embedded | 16.00 MiB | 5/5 | 2,939.23 ms | 604.32 MiB/s | 49.19 MiB |
| 2GB File | verify-detached | 16.00 MiB | 5/5 | 2,934.61 ms | 605.27 MiB/s | 49.31 MiB |
| 2GB File | sign-embedded | 64.00 MiB | 5/5 | 7,003.91 ms | 253.61 MiB/s | 97.50 MiB |
| 2GB File | sign-detached | 64.00 MiB | 5/5 | 2,896.09 ms | 613.32 MiB/s | 97.26 MiB |
| 2GB File | verify-embedded | 64.00 MiB | 5/5 | 2,880.90 ms | 616.56 MiB/s | 97.32 MiB |
| 2GB File | verify-detached | 64.00 MiB | 5/5 | 2,846.23 ms | 624.06 MiB/s | 97.40 MiB |
| 150 MB | sign-embedded | 64.00 KiB | 0/5 | n/a | n/a | n/a |
| 150 MB | sign-detached | 64.00 KiB | 5/5 | 226.43 ms | 684.30 MiB/s | 33.45 MiB |
| 150 MB | verify-embedded | 64.00 KiB | 0/5 | n/a | n/a | n/a |
| 150 MB | verify-detached | 64.00 KiB | 5/5 | 221.03 ms | 701.03 MiB/s | 33.43 MiB |
| 150 MB | sign-embedded | 256.00 KiB | 0/5 | n/a | n/a | n/a |
| 150 MB | sign-detached | 256.00 KiB | 5/5 | 216.87 ms | 714.45 MiB/s | 33.65 MiB |
| 150 MB | verify-embedded | 256.00 KiB | 0/5 | n/a | n/a | n/a |
| 150 MB | verify-detached | 256.00 KiB | 5/5 | 213.50 ms | 725.73 MiB/s | 33.59 MiB |
| 150 MB | sign-embedded | 1.00 MiB | 0/5 | n/a | n/a | n/a |
| 150 MB | sign-detached | 1.00 MiB | 5/5 | 211.88 ms | 731.28 MiB/s | 34.59 MiB |
| 150 MB | verify-embedded | 1.00 MiB | 0/5 | n/a | n/a | n/a |
| 150 MB | verify-detached | 1.00 MiB | 5/5 | 208.73 ms | 742.32 MiB/s | 34.33 MiB |
| 150 MB | sign-embedded | 4.00 MiB | 0/5 | n/a | n/a | n/a |
| 150 MB | sign-detached | 4.00 MiB | 5/5 | 215.89 ms | 717.71 MiB/s | 37.42 MiB |
| 150 MB | verify-embedded | 4.00 MiB | 0/5 | n/a | n/a | n/a |
| 150 MB | verify-detached | 4.00 MiB | 5/5 | 212.92 ms | 727.71 MiB/s | 37.44 MiB |
| 150 MB | sign-embedded | 16.00 MiB | 0/5 | n/a | n/a | n/a |
| 150 MB | sign-detached | 16.00 MiB | 5/5 | 246.56 ms | 628.42 MiB/s | 49.47 MiB |
| 150 MB | verify-embedded | 16.00 MiB | 0/5 | n/a | n/a | n/a |
| 150 MB | verify-detached | 16.00 MiB | 5/5 | 243.27 ms | 636.92 MiB/s | 49.48 MiB |
| 150 MB | sign-embedded | 64.00 MiB | 0/5 | n/a | n/a | n/a |
| 150 MB | sign-detached | 64.00 MiB | 5/5 | 289.69 ms | 534.87 MiB/s | 97.46 MiB |
| 150 MB | verify-embedded | 64.00 MiB | 0/5 | n/a | n/a | n/a |
| 150 MB | verify-detached | 64.00 MiB | 5/5 | 287.99 ms | 538.03 MiB/s | 97.43 MiB |

## Individual runs

| Input | Operation | Repetition | Requested chunk | Duration | Throughput | Progress events | Fallbacks | Status |
|---|---|---:|---:|---:|---:|---:|---:|---|
| system | system-profile | 1 | n/a | 0.50 ms | n/a | 0 | 0 | passed |
| system | system-profile | 2 | n/a | 0.48 ms | n/a | 0 | 0 | passed |
| system | system-profile | 3 | n/a | 0.46 ms | n/a | 0 | 0 | passed |
| system | system-profile | 4 | n/a | 0.47 ms | n/a | 0 | 0 | passed |
| system | system-profile | 5 | n/a | 0.72 ms | n/a | 0 | 0 | passed |
| system | recommended-config | 1 | n/a | 0.60 ms | n/a | 0 | 0 | passed |
| system | recommended-config | 2 | n/a | 0.52 ms | n/a | 0 | 0 | passed |
| system | recommended-config | 3 | n/a | 0.53 ms | n/a | 0 | 0 | passed |
| system | recommended-config | 4 | n/a | 0.49 ms | n/a | 0 | 0 | passed |
| system | recommended-config | 5 | n/a | 0.47 ms | n/a | 0 | 0 | passed |
| 5GB File | sign-embedded | 1 | 64.00 KiB | 1.51 ms | 3,310,711.65 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 1 | 64.00 KiB | 7,312.15 ms | 681.69 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 1 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 1 | 64.00 KiB | 7,318.60 ms | 681.09 MiB/s | 1233 | 0 | passed |
| 5GB File | sign-embedded | 2 | 64.00 KiB | 0.94 ms | 5,288,147.10 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 2 | 64.00 KiB | 7,372.66 ms | 676.09 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 2 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 2 | 64.00 KiB | 7,267.20 ms | 685.90 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 3 | 64.00 KiB | 0.90 ms | 5,539,683.77 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 3 | 64.00 KiB | 7,344.26 ms | 678.71 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 3 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 3 | 64.00 KiB | 7,282.39 ms | 684.47 MiB/s | 1233 | 0 | passed |
| 5GB File | sign-embedded | 4 | 64.00 KiB | 0.96 ms | 5,217,845.13 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 4 | 64.00 KiB | 7,298.26 ms | 682.99 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 4 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 4 | 64.00 KiB | 7,301.86 ms | 682.65 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 5 | 64.00 KiB | 1.01 ms | 4,950,449.36 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 5 | 64.00 KiB | 7,326.76 ms | 680.33 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 5 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 5 | 64.00 KiB | 7,279.58 ms | 684.74 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 1 | 256.00 KiB | 0.90 ms | 5,518,830.22 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 1 | 256.00 KiB | 7,043.87 ms | 707.65 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 1 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 1 | 256.00 KiB | 6,998.15 ms | 712.27 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 2 | 256.00 KiB | 0.94 ms | 5,328,851.25 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 2 | 256.00 KiB | 6,986.29 ms | 713.48 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 2 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 2 | 256.00 KiB | 6,996.95 ms | 712.40 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 3 | 256.00 KiB | 0.99 ms | 5,052,308.39 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 3 | 256.00 KiB | 7,001.95 ms | 711.89 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 3 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 3 | 256.00 KiB | 7,323.34 ms | 680.65 MiB/s | 1233 | 0 | passed |
| 5GB File | sign-embedded | 4 | 256.00 KiB | 1.14 ms | 4,389,017.75 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 4 | 256.00 KiB | 7,171.06 ms | 695.10 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 4 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 4 | 256.00 KiB | 7,014.97 ms | 710.57 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 5 | 256.00 KiB | 0.94 ms | 5,306,160.80 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 5 | 256.00 KiB | 7,149.84 ms | 697.16 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 5 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 5 | 256.00 KiB | 7,006.22 ms | 711.45 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 1 | 1.00 MiB | 0.94 ms | 5,313,513.97 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 1 | 1.00 MiB | 6,950.46 ms | 717.16 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 1 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 1 | 1.00 MiB | 6,952.81 ms | 716.92 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 2 | 1.00 MiB | 1.09 ms | 4,589,877.95 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 2 | 1.00 MiB | 7,037.18 ms | 708.33 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 2 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 2 | 1.00 MiB | 6,949.81 ms | 717.23 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 3 | 1.00 MiB | 1.12 ms | 4,438,257.91 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 3 | 1.00 MiB | 6,958.17 ms | 716.37 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 3 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 3 | 1.00 MiB | 6,934.94 ms | 718.77 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 4 | 1.00 MiB | 0.94 ms | 5,301,082.05 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 4 | 1.00 MiB | 7,002.31 ms | 711.85 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 4 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 4 | 1.00 MiB | 6,941.50 ms | 718.09 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 5 | 1.00 MiB | 0.95 ms | 5,248,060.07 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 5 | 1.00 MiB | 6,954.84 ms | 716.71 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 5 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 5 | 1.00 MiB | 6,963.55 ms | 715.81 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 1 | 4.00 MiB | 0.93 ms | 5,337,981.86 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 1 | 4.00 MiB | 7,022.45 ms | 709.81 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 1 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 1 | 4.00 MiB | 7,016.12 ms | 710.45 MiB/s | 1233 | 0 | passed |
| 5GB File | sign-embedded | 2 | 4.00 MiB | 0.97 ms | 5,116,090.99 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 2 | 4.00 MiB | 7,110.04 ms | 701.07 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 2 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 2 | 4.00 MiB | 7,191.77 ms | 693.10 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 3 | 4.00 MiB | 1.14 ms | 4,371,695.72 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 3 | 4.00 MiB | 7,180.94 ms | 694.14 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 3 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 3 | 4.00 MiB | 7,092.16 ms | 702.83 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 4 | 4.00 MiB | 0.95 ms | 5,244,195.11 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 4 | 4.00 MiB | 7,187.93 ms | 693.47 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 4 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 4 | 4.00 MiB | 7,122.48 ms | 699.84 MiB/s | 1233 | 0 | passed |
| 5GB File | sign-embedded | 5 | 4.00 MiB | 0.91 ms | 5,496,920.44 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 5 | 4.00 MiB | 7,034.72 ms | 708.57 MiB/s | 625 | 0 | passed |
| 5GB File | verify-embedded | 5 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 5 | 4.00 MiB | 7,069.89 ms | 705.05 MiB/s | 1232 | 0 | passed |
| 5GB File | sign-embedded | 1 | 16.00 MiB | 0.92 ms | 5,401,026.61 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 1 | 16.00 MiB | 7,720.30 ms | 645.65 MiB/s | 313 | 0 | passed |
| 5GB File | verify-embedded | 1 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 1 | 16.00 MiB | 7,812.67 ms | 638.02 MiB/s | 618 | 0 | passed |
| 5GB File | sign-embedded | 2 | 16.00 MiB | 0.97 ms | 5,146,198.08 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 2 | 16.00 MiB | 7,609.84 ms | 655.02 MiB/s | 313 | 0 | passed |
| 5GB File | verify-embedded | 2 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 2 | 16.00 MiB | 7,577.01 ms | 657.86 MiB/s | 618 | 0 | passed |
| 5GB File | sign-embedded | 3 | 16.00 MiB | 0.99 ms | 5,034,448.50 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 3 | 16.00 MiB | 7,556.69 ms | 659.63 MiB/s | 313 | 0 | passed |
| 5GB File | verify-embedded | 3 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 3 | 16.00 MiB | 7,608.34 ms | 655.15 MiB/s | 618 | 0 | passed |
| 5GB File | sign-embedded | 4 | 16.00 MiB | 0.96 ms | 5,209,664.98 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 4 | 16.00 MiB | 7,766.43 ms | 641.81 MiB/s | 313 | 0 | passed |
| 5GB File | verify-embedded | 4 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 4 | 16.00 MiB | 7,767.56 ms | 641.72 MiB/s | 618 | 0 | passed |
| 5GB File | sign-embedded | 5 | 16.00 MiB | 1.26 ms | 3,964,533.09 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 5 | 16.00 MiB | 8,097.86 ms | 615.55 MiB/s | 313 | 0 | passed |
| 5GB File | verify-embedded | 5 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 5 | 16.00 MiB | 7,765.73 ms | 641.87 MiB/s | 618 | 0 | passed |
| 5GB File | sign-embedded | 1 | 64.00 MiB | 1.51 ms | 3,309,832.31 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 1 | 64.00 MiB | 7,917.89 ms | 629.54 MiB/s | 79 | 0 | passed |
| 5GB File | verify-embedded | 1 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 1 | 64.00 MiB | 7,962.86 ms | 625.98 MiB/s | 156 | 0 | passed |
| 5GB File | sign-embedded | 2 | 64.00 MiB | 1.07 ms | 4,665,051.43 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 2 | 64.00 MiB | 7,825.08 ms | 637.00 MiB/s | 79 | 0 | passed |
| 5GB File | verify-embedded | 2 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 2 | 64.00 MiB | 7,821.94 ms | 637.26 MiB/s | 156 | 0 | passed |
| 5GB File | sign-embedded | 3 | 64.00 MiB | 1.67 ms | 2,988,194.63 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 3 | 64.00 MiB | 7,862.41 ms | 633.98 MiB/s | 79 | 0 | passed |
| 5GB File | verify-embedded | 3 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 3 | 64.00 MiB | 7,837.67 ms | 635.98 MiB/s | 156 | 0 | passed |
| 5GB File | sign-embedded | 4 | 64.00 MiB | 1.06 ms | 4,680,822.10 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 4 | 64.00 MiB | 7,851.66 ms | 634.85 MiB/s | 79 | 0 | passed |
| 5GB File | verify-embedded | 4 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 4 | 64.00 MiB | 7,919.74 ms | 629.39 MiB/s | 156 | 0 | passed |
| 5GB File | sign-embedded | 5 | 64.00 MiB | 1.26 ms | 3,946,016.04 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 5GB File | sign-detached | 5 | 64.00 MiB | 7,839.06 ms | 635.87 MiB/s | 79 | 0 | passed |
| 5GB File | verify-embedded | 5 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 5GB File | verify-detached | 5 | 64.00 MiB | 7,984.10 ms | 624.32 MiB/s | 156 | 0 | passed |
| 2GB File | sign-embedded | 1 | 64.00 KiB | 28,708.70 ms | 61.87 MiB/s | 571 | 0 | passed |
| 2GB File | sign-detached | 1 | 64.00 KiB | 2,686.47 ms | 661.18 MiB/s | 224 | 0 | passed |
| 2GB File | verify-embedded | 1 | 64.00 KiB | 2,718.44 ms | 653.40 MiB/s | 432 | 0 | passed |
| 2GB File | verify-detached | 1 | 64.00 KiB | 2,617.11 ms | 678.70 MiB/s | 430 | 0 | passed |
| 2GB File | sign-embedded | 2 | 64.00 KiB | 6,916.70 ms | 256.80 MiB/s | 448 | 0 | passed |
| 2GB File | sign-detached | 2 | 64.00 KiB | 2,725.47 ms | 651.72 MiB/s | 224 | 0 | passed |
| 2GB File | verify-embedded | 2 | 64.00 KiB | 2,712.97 ms | 654.72 MiB/s | 432 | 0 | passed |
| 2GB File | verify-detached | 2 | 64.00 KiB | 2,654.43 ms | 669.16 MiB/s | 430 | 0 | passed |
| 2GB File | sign-embedded | 3 | 64.00 KiB | 34,865.46 ms | 50.95 MiB/s | 569 | 0 | passed |
| 2GB File | sign-detached | 3 | 64.00 KiB | 2,683.05 ms | 662.02 MiB/s | 224 | 0 | passed |
| 2GB File | verify-embedded | 3 | 64.00 KiB | 2,700.57 ms | 657.73 MiB/s | 433 | 0 | passed |
| 2GB File | verify-detached | 3 | 64.00 KiB | 2,606.26 ms | 681.53 MiB/s | 430 | 0 | passed |
| 2GB File | sign-embedded | 4 | 64.00 KiB | 63,009.76 ms | 28.19 MiB/s | 738 | 0 | passed |
| 2GB File | sign-detached | 4 | 64.00 KiB | 2,694.26 ms | 659.26 MiB/s | 224 | 0 | passed |
| 2GB File | verify-embedded | 4 | 64.00 KiB | 2,667.37 ms | 665.92 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 4 | 64.00 KiB | 2,653.85 ms | 669.30 MiB/s | 430 | 0 | passed |
| 2GB File | sign-embedded | 5 | 64.00 KiB | 7,058.27 ms | 251.65 MiB/s | 458 | 0 | passed |
| 2GB File | sign-detached | 5 | 64.00 KiB | 2,886.12 ms | 615.44 MiB/s | 224 | 0 | passed |
| 2GB File | verify-embedded | 5 | 64.00 KiB | 2,696.07 ms | 658.83 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 5 | 64.00 KiB | 2,675.17 ms | 663.97 MiB/s | 431 | 0 | passed |
| 2GB File | sign-embedded | 1 | 256.00 KiB | 6,416.78 ms | 276.81 MiB/s | 446 | 0 | passed |
| 2GB File | sign-detached | 1 | 256.00 KiB | 2,576.67 ms | 689.35 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 1 | 256.00 KiB | 2,528.14 ms | 702.59 MiB/s | 429 | 0 | passed |
| 2GB File | verify-detached | 1 | 256.00 KiB | 2,526.82 ms | 702.95 MiB/s | 428 | 0 | passed |
| 2GB File | sign-embedded | 2 | 256.00 KiB | 6,324.50 ms | 280.85 MiB/s | 451 | 0 | passed |
| 2GB File | sign-detached | 2 | 256.00 KiB | 2,585.84 ms | 686.91 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 2 | 256.00 KiB | 2,522.99 ms | 704.02 MiB/s | 429 | 0 | passed |
| 2GB File | verify-detached | 2 | 256.00 KiB | 2,600.09 ms | 683.14 MiB/s | 429 | 0 | passed |
| 2GB File | sign-embedded | 3 | 256.00 KiB | 83,409.21 ms | 21.30 MiB/s | 765 | 0 | passed |
| 2GB File | sign-detached | 3 | 256.00 KiB | 2,599.35 ms | 683.34 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 3 | 256.00 KiB | 2,549.66 ms | 696.66 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 3 | 256.00 KiB | 2,516.61 ms | 705.80 MiB/s | 428 | 0 | passed |
| 2GB File | sign-embedded | 4 | 256.00 KiB | 10,600.38 ms | 167.56 MiB/s | 452 | 0 | passed |
| 2GB File | sign-detached | 4 | 256.00 KiB | 2,652.56 ms | 669.63 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 4 | 256.00 KiB | 2,583.19 ms | 687.62 MiB/s | 430 | 0 | passed |
| 2GB File | verify-detached | 4 | 256.00 KiB | 2,555.36 ms | 695.10 MiB/s | 428 | 0 | passed |
| 2GB File | sign-embedded | 5 | 256.00 KiB | 6,283.42 ms | 282.69 MiB/s | 446 | 0 | passed |
| 2GB File | sign-detached | 5 | 256.00 KiB | 2,688.99 ms | 660.56 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 5 | 256.00 KiB | 2,575.21 ms | 689.75 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 5 | 256.00 KiB | 2,506.23 ms | 708.73 MiB/s | 428 | 0 | passed |
| 2GB File | sign-embedded | 1 | 1.00 MiB | 5,610.45 ms | 316.59 MiB/s | 449 | 0 | passed |
| 2GB File | sign-detached | 1 | 1.00 MiB | 2,597.48 ms | 683.83 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 1 | 1.00 MiB | 2,568.93 ms | 691.43 MiB/s | 430 | 0 | passed |
| 2GB File | verify-detached | 1 | 1.00 MiB | 2,544.37 ms | 698.10 MiB/s | 429 | 0 | passed |
| 2GB File | sign-embedded | 2 | 1.00 MiB | 5,711.03 ms | 311.02 MiB/s | 449 | 0 | passed |
| 2GB File | sign-detached | 2 | 1.00 MiB | 2,550.00 ms | 696.56 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 2 | 1.00 MiB | 2,590.90 ms | 685.57 MiB/s | 429 | 0 | passed |
| 2GB File | verify-detached | 2 | 1.00 MiB | 2,560.07 ms | 693.82 MiB/s | 428 | 0 | passed |
| 2GB File | sign-embedded | 3 | 1.00 MiB | 5,544.31 ms | 320.37 MiB/s | 446 | 0 | passed |
| 2GB File | sign-detached | 3 | 1.00 MiB | 2,595.40 ms | 684.38 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 3 | 1.00 MiB | 2,684.17 ms | 661.75 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 3 | 1.00 MiB | 2,610.55 ms | 680.40 MiB/s | 429 | 0 | passed |
| 2GB File | sign-embedded | 4 | 1.00 MiB | 6,114.17 ms | 290.51 MiB/s | 447 | 0 | passed |
| 2GB File | sign-detached | 4 | 1.00 MiB | 2,727.67 ms | 651.19 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 4 | 1.00 MiB | 2,757.30 ms | 644.20 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 4 | 1.00 MiB | 2,586.83 ms | 686.64 MiB/s | 429 | 0 | passed |
| 2GB File | sign-embedded | 5 | 1.00 MiB | 44,044.03 ms | 40.33 MiB/s | 446 | 0 | passed |
| 2GB File | sign-detached | 5 | 1.00 MiB | 2,767.51 ms | 641.81 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 5 | 1.00 MiB | 2,551.79 ms | 696.08 MiB/s | 430 | 0 | passed |
| 2GB File | verify-detached | 5 | 1.00 MiB | 2,574.92 ms | 689.82 MiB/s | 429 | 0 | passed |
| 2GB File | sign-embedded | 1 | 4.00 MiB | 6,303.72 ms | 281.78 MiB/s | 446 | 0 | passed |
| 2GB File | sign-detached | 1 | 4.00 MiB | 2,648.33 ms | 670.70 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 1 | 4.00 MiB | 2,699.79 ms | 657.92 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 1 | 4.00 MiB | 2,634.64 ms | 674.18 MiB/s | 430 | 0 | passed |
| 2GB File | sign-embedded | 2 | 4.00 MiB | 6,766.36 ms | 262.51 MiB/s | 446 | 0 | passed |
| 2GB File | sign-detached | 2 | 4.00 MiB | 2,709.33 ms | 655.60 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 2 | 4.00 MiB | 2,514.82 ms | 706.31 MiB/s | 430 | 0 | passed |
| 2GB File | verify-detached | 2 | 4.00 MiB | 2,745.16 ms | 647.04 MiB/s | 429 | 0 | passed |
| 2GB File | sign-embedded | 3 | 4.00 MiB | 6,205.63 ms | 286.23 MiB/s | 446 | 0 | passed |
| 2GB File | sign-detached | 3 | 4.00 MiB | 2,699.76 ms | 657.92 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 3 | 4.00 MiB | 2,540.10 ms | 699.28 MiB/s | 430 | 0 | passed |
| 2GB File | verify-detached | 3 | 4.00 MiB | 2,594.24 ms | 684.68 MiB/s | 430 | 0 | passed |
| 2GB File | sign-embedded | 4 | 4.00 MiB | 7,016.43 ms | 253.15 MiB/s | 448 | 0 | passed |
| 2GB File | sign-detached | 4 | 4.00 MiB | 3,188.14 ms | 557.14 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 4 | 4.00 MiB | 2,920.02 ms | 608.30 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 4 | 4.00 MiB | 3,077.24 ms | 577.22 MiB/s | 431 | 0 | passed |
| 2GB File | sign-embedded | 5 | 4.00 MiB | 6,365.58 ms | 279.04 MiB/s | 447 | 0 | passed |
| 2GB File | sign-detached | 5 | 4.00 MiB | 2,752.29 ms | 645.36 MiB/s | 223 | 0 | passed |
| 2GB File | verify-embedded | 5 | 4.00 MiB | 2,595.08 ms | 684.47 MiB/s | 431 | 0 | passed |
| 2GB File | verify-detached | 5 | 4.00 MiB | 2,599.19 ms | 683.38 MiB/s | 429 | 0 | passed |
| 2GB File | sign-embedded | 1 | 16.00 MiB | 44,977.18 ms | 39.49 MiB/s | 224 | 0 | passed |
| 2GB File | sign-detached | 1 | 16.00 MiB | 3,295.16 ms | 539.04 MiB/s | 112 | 0 | passed |
| 2GB File | verify-embedded | 1 | 16.00 MiB | 3,040.34 ms | 584.23 MiB/s | 218 | 0 | passed |
| 2GB File | verify-detached | 1 | 16.00 MiB | 2,945.39 ms | 603.05 MiB/s | 217 | 0 | passed |
| 2GB File | sign-embedded | 2 | 16.00 MiB | 6,721.49 ms | 264.26 MiB/s | 224 | 0 | passed |
| 2GB File | sign-detached | 2 | 16.00 MiB | 2,947.70 ms | 602.58 MiB/s | 112 | 0 | passed |
| 2GB File | verify-embedded | 2 | 16.00 MiB | 3,125.25 ms | 568.35 MiB/s | 218 | 0 | passed |
| 2GB File | verify-detached | 2 | 16.00 MiB | 2,831.11 ms | 627.40 MiB/s | 217 | 0 | passed |
| 2GB File | sign-embedded | 3 | 16.00 MiB | 6,071.21 ms | 292.57 MiB/s | 224 | 0 | passed |
| 2GB File | sign-detached | 3 | 16.00 MiB | 2,839.68 ms | 625.50 MiB/s | 112 | 0 | passed |
| 2GB File | verify-embedded | 3 | 16.00 MiB | 2,903.30 ms | 611.80 MiB/s | 217 | 0 | passed |
| 2GB File | verify-detached | 3 | 16.00 MiB | 2,944.58 ms | 603.22 MiB/s | 218 | 0 | passed |
| 2GB File | sign-embedded | 4 | 16.00 MiB | 6,701.48 ms | 265.05 MiB/s | 224 | 0 | passed |
| 2GB File | sign-detached | 4 | 16.00 MiB | 2,903.08 ms | 611.84 MiB/s | 112 | 0 | passed |
| 2GB File | verify-embedded | 4 | 16.00 MiB | 2,939.23 ms | 604.32 MiB/s | 218 | 0 | passed |
| 2GB File | verify-detached | 4 | 16.00 MiB | 2,934.61 ms | 605.27 MiB/s | 218 | 0 | passed |
| 2GB File | sign-embedded | 5 | 16.00 MiB | 6,619.44 ms | 268.34 MiB/s | 224 | 0 | passed |
| 2GB File | sign-detached | 5 | 16.00 MiB | 2,898.48 ms | 612.81 MiB/s | 112 | 0 | passed |
| 2GB File | verify-embedded | 5 | 16.00 MiB | 2,900.46 ms | 612.40 MiB/s | 218 | 0 | passed |
| 2GB File | verify-detached | 5 | 16.00 MiB | 2,817.91 ms | 630.34 MiB/s | 217 | 0 | passed |
| 2GB File | sign-embedded | 1 | 64.00 MiB | 6,905.83 ms | 257.21 MiB/s | 58 | 0 | passed |
| 2GB File | sign-detached | 1 | 64.00 MiB | 2,906.29 ms | 611.17 MiB/s | 29 | 0 | passed |
| 2GB File | verify-embedded | 1 | 64.00 MiB | 2,869.14 ms | 619.08 MiB/s | 57 | 0 | passed |
| 2GB File | verify-detached | 1 | 64.00 MiB | 2,841.75 ms | 625.05 MiB/s | 57 | 0 | passed |
| 2GB File | sign-embedded | 2 | 64.00 MiB | 6,842.12 ms | 259.60 MiB/s | 58 | 0 | passed |
| 2GB File | sign-detached | 2 | 64.00 MiB | 2,879.38 ms | 616.88 MiB/s | 29 | 0 | passed |
| 2GB File | verify-embedded | 2 | 64.00 MiB | 2,886.31 ms | 615.40 MiB/s | 57 | 0 | passed |
| 2GB File | verify-detached | 2 | 64.00 MiB | 2,852.77 ms | 622.63 MiB/s | 57 | 0 | passed |
| 2GB File | sign-embedded | 3 | 64.00 MiB | 45,043.36 ms | 39.43 MiB/s | 58 | 0 | passed |
| 2GB File | sign-detached | 3 | 64.00 MiB | 2,913.97 ms | 609.56 MiB/s | 29 | 0 | passed |
| 2GB File | verify-embedded | 3 | 64.00 MiB | 2,934.84 ms | 605.23 MiB/s | 57 | 0 | passed |
| 2GB File | verify-detached | 3 | 64.00 MiB | 2,845.66 ms | 624.19 MiB/s | 57 | 0 | passed |
| 2GB File | sign-embedded | 4 | 64.00 MiB | 7,394.06 ms | 240.22 MiB/s | 58 | 0 | passed |
| 2GB File | sign-detached | 4 | 64.00 MiB | 2,856.71 ms | 621.77 MiB/s | 29 | 0 | passed |
| 2GB File | verify-embedded | 4 | 64.00 MiB | 2,871.00 ms | 618.68 MiB/s | 57 | 0 | passed |
| 2GB File | verify-detached | 4 | 64.00 MiB | 2,870.07 ms | 618.88 MiB/s | 57 | 0 | passed |
| 2GB File | sign-embedded | 5 | 64.00 MiB | 7,003.91 ms | 253.61 MiB/s | 58 | 0 | passed |
| 2GB File | sign-detached | 5 | 64.00 MiB | 2,896.09 ms | 613.32 MiB/s | 29 | 0 | passed |
| 2GB File | verify-embedded | 5 | 64.00 MiB | 2,880.90 ms | 616.56 MiB/s | 57 | 0 | passed |
| 2GB File | verify-detached | 5 | 64.00 MiB | 2,846.23 ms | 624.06 MiB/s | 57 | 0 | passed |
| 150 MB | sign-embedded | 1 | 64.00 KiB | 1.90 ms | 81,349.01 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 1 | 64.00 KiB | 303.89 ms | 509.87 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 1 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 1 | 64.00 KiB | 219.33 ms | 706.45 MiB/s | 24 | 0 | passed |
| 150 MB | sign-embedded | 2 | 64.00 KiB | 0.96 ms | 162,127.71 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 2 | 64.00 KiB | 220.90 ms | 701.42 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 2 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 2 | 64.00 KiB | 219.19 ms | 706.89 MiB/s | 24 | 0 | passed |
| 150 MB | sign-embedded | 3 | 64.00 KiB | 0.96 ms | 161,132.96 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 3 | 64.00 KiB | 223.67 ms | 692.74 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 3 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 3 | 64.00 KiB | 221.03 ms | 701.03 MiB/s | 24 | 0 | passed |
| 150 MB | sign-embedded | 4 | 64.00 KiB | 1.06 ms | 145,858.47 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 4 | 64.00 KiB | 228.67 ms | 677.59 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 4 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 4 | 64.00 KiB | 226.62 ms | 683.74 MiB/s | 25 | 0 | passed |
| 150 MB | sign-embedded | 5 | 64.00 KiB | 0.93 ms | 166,859.20 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 5 | 64.00 KiB | 226.43 ms | 684.30 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 5 | 64.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 5 | 64.00 KiB | 224.78 ms | 689.32 MiB/s | 24 | 0 | passed |
| 150 MB | sign-embedded | 1 | 256.00 KiB | 1.00 ms | 155,536.49 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 1 | 256.00 KiB | 216.87 ms | 714.45 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 1 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 1 | 256.00 KiB | 213.50 ms | 725.73 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 2 | 256.00 KiB | 1.15 ms | 134,244.89 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 2 | 256.00 KiB | 228.34 ms | 678.56 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 2 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 2 | 256.00 KiB | 219.49 ms | 705.94 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 3 | 256.00 KiB | 0.98 ms | 157,528.93 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 3 | 256.00 KiB | 217.70 ms | 711.73 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 3 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 3 | 256.00 KiB | 208.47 ms | 743.25 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 4 | 256.00 KiB | 0.92 ms | 167,907.95 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 4 | 256.00 KiB | 213.79 ms | 724.75 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 4 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 4 | 256.00 KiB | 213.69 ms | 725.10 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 5 | 256.00 KiB | 1.08 ms | 142,885.88 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 5 | 256.00 KiB | 215.95 ms | 717.51 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 5 | 256.00 KiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 5 | 256.00 KiB | 210.09 ms | 737.53 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 1 | 1.00 MiB | 0.95 ms | 163,152.00 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 1 | 1.00 MiB | 211.31 ms | 733.25 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 1 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 1 | 1.00 MiB | 208.13 ms | 744.48 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 2 | 1.00 MiB | 0.91 ms | 170,120.17 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 2 | 1.00 MiB | 209.43 ms | 739.83 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 2 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 2 | 1.00 MiB | 210.54 ms | 735.94 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 3 | 1.00 MiB | 0.94 ms | 165,187.05 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 3 | 1.00 MiB | 239.38 ms | 647.28 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 3 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 3 | 1.00 MiB | 208.73 ms | 742.32 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 4 | 1.00 MiB | 0.93 ms | 166,393.31 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 4 | 1.00 MiB | 211.88 ms | 731.28 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 4 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 4 | 1.00 MiB | 209.06 ms | 741.15 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 5 | 1.00 MiB | 1.00 ms | 155,458.47 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 5 | 1.00 MiB | 212.80 ms | 728.13 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 5 | 1.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 5 | 1.00 MiB | 208.53 ms | 743.05 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 1 | 4.00 MiB | 0.96 ms | 161,401.51 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 1 | 4.00 MiB | 215.89 ms | 717.71 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 1 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 1 | 4.00 MiB | 211.51 ms | 732.57 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 2 | 4.00 MiB | 0.93 ms | 165,823.47 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 2 | 4.00 MiB | 215.68 ms | 718.39 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 2 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 2 | 4.00 MiB | 211.13 ms | 733.90 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 3 | 4.00 MiB | 0.92 ms | 168,199.58 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 3 | 4.00 MiB | 215.55 ms | 718.84 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 3 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 3 | 4.00 MiB | 214.10 ms | 723.69 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 4 | 4.00 MiB | 0.97 ms | 159,836.45 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 4 | 4.00 MiB | 218.31 ms | 709.76 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 4 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 4 | 4.00 MiB | 212.92 ms | 727.71 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 5 | 4.00 MiB | 0.95 ms | 163,306.76 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 5 | 4.00 MiB | 216.61 ms | 715.31 MiB/s | 21 | 0 | passed |
| 150 MB | verify-embedded | 5 | 4.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 5 | 4.00 MiB | 214.20 ms | 723.35 MiB/s | 23 | 0 | passed |
| 150 MB | sign-embedded | 1 | 16.00 MiB | 0.93 ms | 167,490.49 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 1 | 16.00 MiB | 249.71 ms | 620.50 MiB/s | 11 | 0 | passed |
| 150 MB | verify-embedded | 1 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 1 | 16.00 MiB | 242.73 ms | 638.33 MiB/s | 13 | 0 | passed |
| 150 MB | sign-embedded | 2 | 16.00 MiB | 0.94 ms | 164,171.92 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 2 | 16.00 MiB | 246.56 ms | 628.42 MiB/s | 11 | 0 | passed |
| 150 MB | verify-embedded | 2 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 2 | 16.00 MiB | 244.65 ms | 633.33 MiB/s | 14 | 0 | passed |
| 150 MB | sign-embedded | 3 | 16.00 MiB | 1.07 ms | 145,012.12 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 3 | 16.00 MiB | 243.77 ms | 635.61 MiB/s | 11 | 0 | passed |
| 150 MB | verify-embedded | 3 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 3 | 16.00 MiB | 247.71 ms | 625.52 MiB/s | 14 | 0 | passed |
| 150 MB | sign-embedded | 4 | 16.00 MiB | 1.00 ms | 155,209.31 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 4 | 16.00 MiB | 250.49 ms | 618.58 MiB/s | 11 | 0 | passed |
| 150 MB | verify-embedded | 4 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 4 | 16.00 MiB | 241.34 ms | 642.02 MiB/s | 14 | 0 | passed |
| 150 MB | sign-embedded | 5 | 16.00 MiB | 0.92 ms | 167,780.68 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 5 | 16.00 MiB | 245.18 ms | 631.96 MiB/s | 11 | 0 | passed |
| 150 MB | verify-embedded | 5 | 16.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 5 | 16.00 MiB | 243.27 ms | 636.92 MiB/s | 14 | 0 | passed |
| 150 MB | sign-embedded | 1 | 64.00 MiB | 0.92 ms | 168,053.64 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 1 | 64.00 MiB | 290.34 ms | 533.67 MiB/s | 4 | 0 | passed |
| 150 MB | verify-embedded | 1 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 1 | 64.00 MiB | 288.15 ms | 537.72 MiB/s | 6 | 0 | passed |
| 150 MB | sign-embedded | 2 | 64.00 MiB | 0.92 ms | 169,246.81 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 2 | 64.00 MiB | 291.37 ms | 531.78 MiB/s | 4 | 0 | passed |
| 150 MB | verify-embedded | 2 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 2 | 64.00 MiB | 285.64 ms | 542.44 MiB/s | 6 | 0 | passed |
| 150 MB | sign-embedded | 3 | 64.00 MiB | 0.96 ms | 161,552.97 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 3 | 64.00 MiB | 289.25 ms | 535.67 MiB/s | 4 | 0 | passed |
| 150 MB | verify-embedded | 3 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 3 | 64.00 MiB | 310.50 ms | 499.02 MiB/s | 6 | 0 | passed |
| 150 MB | sign-embedded | 4 | 64.00 MiB | 0.98 ms | 157,737.41 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 4 | 64.00 MiB | 289.20 ms | 535.77 MiB/s | 4 | 0 | passed |
| 150 MB | verify-embedded | 4 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 4 | 64.00 MiB | 287.99 ms | 538.03 MiB/s | 6 | 0 | passed |
| 150 MB | sign-embedded | 5 | 64.00 MiB | 0.93 ms | 166,661.78 MiB/s | 0 | 0 | failed: Tauri command sign_file_embedded_stream failed: {"kind":"invalid","message":"This MP4/MOV places its moov metadata before media data. Expanding moov can shift absolute media chunk offsets; use detached streaming signing or a file with moov after mdat until chunk-offset rebasing is available."} |
| 150 MB | sign-detached | 5 | 64.00 MiB | 289.69 ms | 534.87 MiB/s | 4 | 0 | passed |
| 150 MB | verify-embedded | 5 | 64.00 MiB | 0.00 ms | n/a | 0 | 0 | failed: Skipped: Embedded output unavailable; include sign-embedded in --operations. |
| 150 MB | verify-detached | 5 | 64.00 MiB | 285.71 ms | 542.33 MiB/s | 6 | 0 | passed |

## System profile

| Property | Captured value |
|---|---|
| Operating system | Windows |
| OS version | 11 (26300) |
| Kernel | 26300 |
| Architecture | x86_64 |
| CPU model | AMD Ryzen 7 3700X 8-Core Processor              |
| CPU vendor | AuthenticAMD |
| Physical cores | 8 |
| Logical threads | 16 |
| CPU frequency | 3593 MHz |
| Total RAM | 63.94 GiB |
| Available RAM at capture | 31.29 GiB |
| Used RAM at capture | 32.65 GiB |
| Total swap | 23.00 GiB |
| Used swap | 0 B |
| Rust compiler | rustc 1.99.0 (b940084d7 2026-09-28) |
| Plugin architecture | x86_64 |
| Plugin logical threads | 16 |
| Plugin total memory | 63.94 GiB |
| Plugin available memory | 31.29 GiB |
| Plugin cgroup memory limit | n/a |
| Plugin memory probe succeeded | True |

### GPU inventory

| Vendor | Model | Total VRAM | Used VRAM | Utilization |
|---|---|---:|---:|---:|
| NVIDIA Corporation | NVIDIA GeForce RTX 2060 | 5.81 GiB | 0 B | n/a |

Detected by sysinfo 0.40.4 GPU inventory.


## Methodology and limitations

- Commands run through Tauri MockRuntime and actual plugin command handlers; this is not a production webview renderer or operating-system IPC benchmark.
- File measurements include plugin validation, system-resource probing, blocking-pool scheduling, shared client mutex acquisition, native file I/O, progress events, and result serialization.
- An ephemeral signing identity is created in an in-memory SQLite database. Session hydration and account creation are excluded from measured intervals.
- The OS filesystem cache is not flushed. Repetitions can become warm-cache measurements.
- RSS and CPU are sampled every 100 ms; very short operations may complete before transient peaks are sampled.
- Only native-path streaming commands are measured. Legacy FileInput commands materialize file bytes in memory and are not part of this large-file suite.
- GPU inventory is informational; this signing and verification workload does not claim GPU acceleration.
- File paths in the JSON result are absolute local paths. Review before sharing the file.
- The report aggregates only operation combinations actually present in the JSON; empty or skipped data is not interpreted as a zero-duration result.

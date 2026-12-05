//! Experimental CLI benchmark comparing pronunciation scoring services on child recordings.

mod scorer;
mod spearman;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::Context;
use serde::{Deserialize, Serialize};

use scorer::{scorers_from_env, Scorer};
use spearman::spearman_rho;

#[derive(Debug, Deserialize)]
struct LabelRow {
    file: String,
    word: String,
    teacher_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct ResultRow {
    file: String,
    provider: String,
    overall_score: Option<f64>,
    phoneme_scores: String,
    latency_ms: u64,
    error: String,
}

#[derive(Debug, PartialEq)]
struct ProviderSummary {
    provider: String,
    total: usize,
    ok_count: usize,
    error_count: usize,
    avg_latency_ms: Option<f64>,
    spearman_rho: Option<f64>,
}

fn read_labels(path: &Path) -> anyhow::Result<Vec<LabelRow>> {
    let mut reader = csv::Reader::from_path(path)
        .with_context(|| format!("failed to open labels CSV at {}", path.display()))?;
    let mut rows = Vec::new();
    for record in reader.deserialize::<LabelRow>() {
        let row = record.with_context(|| format!("invalid row in {}", path.display()))?;
        rows.push(row);
    }
    Ok(rows)
}

fn read_results(path: &Path) -> anyhow::Result<Vec<ResultRow>> {
    let mut reader = csv::Reader::from_path(path)
        .with_context(|| format!("failed to open results CSV at {}", path.display()))?;
    let mut rows = Vec::new();
    for record in reader.deserialize::<ResultRow>() {
        let row = record.with_context(|| format!("invalid row in {}", path.display()))?;
        rows.push(row);
    }
    Ok(rows)
}

fn write_results(path: &Path, rows: &[ResultRow]) -> anyhow::Result<()> {
    let mut writer = csv::Writer::from_path(path)
        .with_context(|| format!("failed to create results CSV at {}", path.display()))?;

    if rows.is_empty() {
        writer.write_record([
            "file",
            "provider",
            "overall_score",
            "phoneme_scores",
            "latency_ms",
            "error",
        ])?;
    } else {
        for row in rows {
            writer.serialize(row)?;
        }
    }

    writer.flush()?;
    Ok(())
}

fn resolve_audio_path(labels_path: &Path, audio_file: &str) -> PathBuf {
    let candidate = Path::new(audio_file);
    if candidate.is_absolute() {
        return candidate.to_path_buf();
    }
    match labels_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(candidate),
        _ => candidate.to_path_buf(),
    }
}

async fn run_benchmark(
    labels_path: &Path,
    results_path: &Path,
    scorers: &[Box<dyn Scorer>],
) -> anyhow::Result<Vec<ResultRow>> {
    let labels = read_labels(labels_path)?;
    let mut results = Vec::with_capacity(labels.len() * scorers.len());

    for label in &labels {
        let audio_path = resolve_audio_path(labels_path, &label.file);
        let wav_result = tokio::fs::read(&audio_path).await;

        for scorer in scorers {
            let provider = scorer.name().to_owned();
            match &wav_result {
                Err(err) => {
                    results.push(ResultRow {
                        file: label.file.clone(),
                        provider,
                        overall_score: None,
                        phoneme_scores: "[]".to_owned(),
                        latency_ms: 0,
                        error: format!("failed to read {}: {err}", audio_path.display()),
                    });
                }
                Ok(wav_bytes) => {
                    let started = Instant::now();
                    let outcome = scorer.score(wav_bytes, &label.word).await;
                    let latency_ms =
                        u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

                    match outcome {
                        Ok(score) => {
                            let phoneme_scores = serde_json::to_string(&score.phoneme_scores)
                                .unwrap_or_else(|_| "[]".to_owned());
                            results.push(ResultRow {
                                file: label.file.clone(),
                                provider,
                                overall_score: Some(score.overall_score),
                                phoneme_scores,
                                latency_ms,
                                error: String::new(),
                            });
                        }
                        Err(err) => {
                            results.push(ResultRow {
                                file: label.file.clone(),
                                provider,
                                overall_score: None,
                                phoneme_scores: "[]".to_owned(),
                                latency_ms,
                                error: err.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    write_results(results_path, &results)?;
    Ok(results)
}

fn summarize_by_provider(labels: &[LabelRow], results: &[ResultRow]) -> Vec<ProviderSummary> {
    let teacher_by_file: HashMap<&str, f64> = labels
        .iter()
        .map(|row| (row.file.as_str(), row.teacher_score))
        .collect();

    let mut grouped: BTreeMap<&str, Vec<&ResultRow>> = BTreeMap::new();
    for row in results {
        grouped.entry(row.provider.as_str()).or_default().push(row);
    }

    let mut summaries = Vec::with_capacity(grouped.len());
    for (provider, rows) in grouped {
        let total = rows.len();
        let mut ok_count = 0usize;
        let mut error_count = 0usize;
        let mut latency_sum = 0u128;
        let mut xs = Vec::new();
        let mut ys = Vec::new();

        for row in rows {
            if row.error.is_empty() {
                if let Some(score) = row.overall_score {
                    ok_count += 1;
                    latency_sum += u128::from(row.latency_ms);
                    if let Some(&teacher_score) = teacher_by_file.get(row.file.as_str()) {
                        xs.push(score);
                        ys.push(teacher_score);
                    }
                } else {
                    error_count += 1;
                }
            } else {
                error_count += 1;
            }
        }

        let avg_latency_ms = if ok_count == 0 {
            None
        } else {
            Some(latency_sum as f64 / ok_count as f64)
        };

        summaries.push(ProviderSummary {
            provider: provider.to_owned(),
            total,
            ok_count,
            error_count,
            avg_latency_ms,
            spearman_rho: spearman_rho(&xs, &ys),
        });
    }

    summaries
}

fn print_summary(summaries: &[ProviderSummary]) {
    if summaries.is_empty() {
        println!("Chưa có kết quả nào để tính tương quan Spearman.");
        return;
    }

    println!("\nKết quả tổng hợp theo nhà cung cấp:");
    println!(
        "{:<12} | {:<9} | {:<14} | {:<12}",
        "Provider", "Thành công", "Độ trễ TB (ms)", "Spearman rho"
    );
    println!("{:-<12}-+-{:-<9}-+-{:-<14}-+-{:-<12}", "", "", "", "");

    for item in summaries {
        let counts = format!("{}/{}", item.ok_count, item.total);
        let latency = item
            .avg_latency_ms
            .map(|v| format!("{v:.1}"))
            .unwrap_or_else(|| "N/A".to_owned());
        let rho = item
            .spearman_rho
            .map(|v| format!("{v:.4}"))
            .unwrap_or_else(|| "N/A".to_owned());
        println!(
            "{:<12} | {:<9} | {:<14} | {:<12}",
            item.provider, counts, latency, rho
        );
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.len() == 3 && args[0] == "--spearman" {
        let labels_path = Path::new(&args[1]);
        let results_path = Path::new(&args[2]);
        let labels = read_labels(labels_path)?;
        let results = read_results(results_path)?;
        let summaries = summarize_by_provider(&labels, &results);
        print_summary(&summaries);
        return Ok(());
    }

    if args.len() != 2 {
        anyhow::bail!(
            "Cách dùng:\n  asr-bench <labels.csv> <results.csv>\n  asr-bench --spearman <labels.csv> <results.csv>"
        );
    }

    let labels_path = Path::new(&args[0]);
    let results_path = Path::new(&args[1]);

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .context("failed to build HTTP client")?;
    let scorers = scorers_from_env(client);

    if scorers.is_empty() {
        eprintln!(
            "Không tìm thấy key nhà cung cấp nào trong env \
             (AZURE_SPEECH_KEY + AZURE_SPEECH_REGION hoặc SPEECHACE_KEY) — bỏ qua gọi API."
        );
    }

    let results = run_benchmark(labels_path, results_path, &scorers).await?;
    let labels = read_labels(labels_path)?;
    let summaries = summarize_by_provider(&labels, &results);

    println!(
        "Đã ghi {} dòng vào {}",
        results.len(),
        results_path.display()
    );
    print_summary(&summaries);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::pin::Pin;
    use std::time::{SystemTime, UNIX_EPOCH};

    use scorer::{PhonemeScore, ScoreResult};

    struct MockScorer {
        provider: &'static str,
    }

    impl Scorer for MockScorer {
        fn name(&self) -> &'static str {
            self.provider
        }

        fn score<'a>(
            &'a self,
            _wav_bytes: &'a [u8],
            reference_word: &'a str,
        ) -> Pin<Box<dyn Future<Output = anyhow::Result<ScoreResult>> + Send + 'a>> {
            Box::pin(async move {
                match reference_word {
                    "fail" => anyhow::bail!("simulated provider error"),
                    "apple" => Ok(ScoreResult {
                        overall_score: 40.0,
                        phoneme_scores: vec![PhonemeScore {
                            phoneme: "æ".to_owned(),
                            score: 40.0,
                        }],
                    }),
                    "cat" => Ok(ScoreResult {
                        overall_score: 65.0,
                        phoneme_scores: vec![PhonemeScore {
                            phoneme: "æ".to_owned(),
                            score: 65.0,
                        }],
                    }),
                    _ => Ok(ScoreResult {
                        overall_score: 92.0,
                        phoneme_scores: vec![PhonemeScore {
                            phoneme: "θ".to_owned(),
                            score: 92.0,
                        }],
                    }),
                }
            })
        }
    }

    #[tokio::test]
    async fn benchmark_with_mock_scorer_writes_csv_and_computes_spearman() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let temp_dir =
            std::env::temp_dir().join(format!("asr_bench_test_{}_{}", std::process::id(), nanos));
        std::fs::create_dir_all(&temp_dir).unwrap();

        for name in ["a.wav", "b.wav", "c.wav", "d.wav"] {
            std::fs::write(temp_dir.join(name), b"RIFFfakewav").unwrap();
        }

        let labels_path = temp_dir.join("labels.csv");
        let results_path = temp_dir.join("results.csv");
        std::fs::write(
            &labels_path,
            "file,word,teacher_score\na.wav,apple,1\nb.wav,cat,3\nc.wav,three,5\nd.wav,fail,2\n",
        )
        .unwrap();

        let scorers: Vec<Box<dyn Scorer>> = vec![Box::new(MockScorer { provider: "mock" })];
        let written = run_benchmark(&labels_path, &results_path, &scorers)
            .await
            .unwrap();
        assert_eq!(written.len(), 4);

        let read_back = read_results(&results_path).unwrap();
        assert_eq!(read_back.len(), 4);
        assert_eq!(read_back[0].provider, "mock");
        assert_eq!(read_back[0].overall_score, Some(40.0));
        assert!(read_back[0].phoneme_scores.contains("\"phoneme\":\"æ\""));
        assert!(read_back[3].error.contains("simulated provider error"));
        assert_eq!(read_back[3].overall_score, None);

        let labels = read_labels(&labels_path).unwrap();
        let summaries = summarize_by_provider(&labels, &read_back);
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].ok_count, 3);
        assert_eq!(summaries[0].error_count, 1);
        assert!((summaries[0].spearman_rho.unwrap() - 1.0).abs() < 1e-12);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn summarize_handles_multiple_providers_and_errors() {
        let labels = vec![
            LabelRow {
                file: "1.wav".to_owned(),
                word: "apple".to_owned(),
                teacher_score: 2.0,
            },
            LabelRow {
                file: "2.wav".to_owned(),
                word: "three".to_owned(),
                teacher_score: 5.0,
            },
        ];

        let results = vec![
            ResultRow {
                file: "1.wav".to_owned(),
                provider: "azure".to_owned(),
                overall_score: Some(50.0),
                phoneme_scores: "[]".to_owned(),
                latency_ms: 120,
                error: String::new(),
            },
            ResultRow {
                file: "2.wav".to_owned(),
                provider: "azure".to_owned(),
                overall_score: Some(90.0),
                phoneme_scores: "[]".to_owned(),
                latency_ms: 140,
                error: String::new(),
            },
            ResultRow {
                file: "1.wav".to_owned(),
                provider: "speechace".to_owned(),
                overall_score: None,
                phoneme_scores: "[]".to_owned(),
                latency_ms: 50,
                error: "timeout".to_owned(),
            },
            ResultRow {
                file: "2.wav".to_owned(),
                provider: "speechace".to_owned(),
                overall_score: Some(85.0),
                phoneme_scores: "[]".to_owned(),
                latency_ms: 200,
                error: String::new(),
            },
        ];

        let summaries = summarize_by_provider(&labels, &results);
        assert_eq!(summaries.len(), 2);

        assert_eq!(summaries[0].provider, "azure");
        assert_eq!(summaries[0].ok_count, 2);
        assert_eq!(summaries[0].error_count, 0);
        assert!((summaries[0].avg_latency_ms.unwrap() - 130.0).abs() < 1e-12);
        assert!((summaries[0].spearman_rho.unwrap() - 1.0).abs() < 1e-12);

        assert_eq!(summaries[1].provider, "speechace");
        assert_eq!(summaries[1].ok_count, 1);
        assert_eq!(summaries[1].error_count, 1);
        assert_eq!(summaries[1].spearman_rho, None);
    }
}

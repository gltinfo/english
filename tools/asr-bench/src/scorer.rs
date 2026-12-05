//! Provider trait and REST implementations for Azure Pronunciation Assessment and SpeechAce.

use std::future::Future;
use std::pin::Pin;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Per-phoneme score returned by a pronunciation scoring provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhonemeScore {
    pub phoneme: String,
    pub score: f64,
}

/// Normalized pronunciation assessment result for a single recording.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoreResult {
    pub overall_score: f64,
    pub phoneme_scores: Vec<PhonemeScore>,
}

/// Dyn-compatible interface implemented by each external pronunciation scoring provider.
pub trait Scorer: Send + Sync {
    fn name(&self) -> &'static str;

    fn score<'a>(
        &'a self,
        wav_bytes: &'a [u8],
        reference_word: &'a str,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<ScoreResult>> + Send + 'a>>;
}

/// Azure AI Speech Pronunciation Assessment REST client (short audio endpoint).
pub struct AzureScorer {
    key: String,
    language: String,
    endpoint: String,
    client: reqwest::Client,
}

impl AzureScorer {
    pub fn new(
        key: String,
        region: String,
        language: String,
        endpoint: Option<String>,
        client: reqwest::Client,
    ) -> Self {
        let endpoint = endpoint
            .filter(|e| !e.trim().is_empty())
            .unwrap_or_else(|| format!("https://{region}.stt.speech.microsoft.com"));
        Self {
            key,
            language,
            endpoint,
            client,
        }
    }
}

/// Encode the Azure `Pronunciation-Assessment` HTTP header JSON payload as base64.
pub fn build_azure_assessment_header(reference_word: &str) -> anyhow::Result<String> {
    let payload = json!({
        "ReferenceText": reference_word,
        "GradingSystem": "HundredMark",
        "Granularity": "Phoneme",
        "Dimension": "Comprehensive",
        "PhonemeAlphabet": "IPA",
        "EnableMiscue": true
    });
    let serialized = serde_json::to_vec(&payload)?;
    Ok(STANDARD.encode(serialized))
}

/// Parse Azure Speech REST JSON into [`ScoreResult`], supporting nested and flat score objects.
pub fn parse_azure_response(body: &str) -> anyhow::Result<ScoreResult> {
    let root: Value = serde_json::from_str(body)?;

    if let Some(status) = root.get("RecognitionStatus").and_then(Value::as_str) {
        if status != "Success" {
            anyhow::bail!("Azure recognition status: {status}");
        }
    }

    let nbest = root
        .get("NBest")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .ok_or_else(|| anyhow::anyhow!("Azure response missing NBest[0]"))?;

    let overall_score = nbest
        .get("PronunciationAssessment")
        .and_then(|pa| pa.get("PronScore").or_else(|| pa.get("AccuracyScore")))
        .or_else(|| nbest.get("PronScore"))
        .or_else(|| nbest.get("AccuracyScore"))
        .and_then(Value::as_f64)
        .ok_or_else(|| {
            anyhow::anyhow!("Azure NBest[0] missing PronunciationAssessment/PronScore")
        })?;

    let mut phoneme_scores = Vec::new();
    if let Some(words) = nbest.get("Words").and_then(Value::as_array) {
        for word in words {
            if let Some(phonemes) = word.get("Phonemes").and_then(Value::as_array) {
                for phone in phonemes {
                    let Some(symbol) = phone.get("Phoneme").and_then(Value::as_str) else {
                        continue;
                    };
                    let score = phone
                        .get("PronunciationAssessment")
                        .and_then(|pa| pa.get("AccuracyScore"))
                        .or_else(|| phone.get("AccuracyScore"))
                        .and_then(Value::as_f64);
                    if let Some(score) = score {
                        phoneme_scores.push(PhonemeScore {
                            phoneme: symbol.to_owned(),
                            score,
                        });
                    }
                }
            }
        }
    }

    Ok(ScoreResult {
        overall_score,
        phoneme_scores,
    })
}

impl Scorer for AzureScorer {
    fn name(&self) -> &'static str {
        "azure"
    }

    fn score<'a>(
        &'a self,
        wav_bytes: &'a [u8],
        reference_word: &'a str,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<ScoreResult>> + Send + 'a>> {
        Box::pin(async move {
            let assessment_header = build_azure_assessment_header(reference_word)?;
            let url = format!(
                "{}/speech/recognition/conversation/cognitiveservices/v1",
                self.endpoint.trim_end_matches('/')
            );

            let response = self
                .client
                .post(&url)
                .query(&[("language", self.language.as_str()), ("format", "detailed")])
                .header("Ocp-Apim-Subscription-Key", &self.key)
                .header(
                    "Content-Type",
                    "audio/wav; codecs=audio/pcm; samplerate=16000",
                )
                .header("Accept", "application/json")
                .header("Pronunciation-Assessment", assessment_header)
                .body(wav_bytes.to_vec())
                .send()
                .await
                .map_err(|err| anyhow::anyhow!("Azure request failed: {}", err.without_url()))?;

            let status = response.status();
            let body = response.text().await.map_err(|err| {
                anyhow::anyhow!("Azure response read failed: {}", err.without_url())
            })?;

            if !status.is_success() {
                let snippet: String = body.chars().take(200).collect();
                anyhow::bail!("Azure HTTP {status}: {snippet}");
            }

            parse_azure_response(&body)
        })
    }
}

/// SpeechAce API v9 REST client (`Score Text` endpoint).
pub struct SpeechAceScorer {
    key: String,
    dialect: String,
    endpoint: String,
    client: reqwest::Client,
}

impl SpeechAceScorer {
    pub fn new(
        key: String,
        dialect: String,
        endpoint: Option<String>,
        client: reqwest::Client,
    ) -> Self {
        let endpoint = endpoint
            .filter(|e| !e.trim().is_empty())
            .unwrap_or_else(|| "https://api.speechace.co".to_owned());
        Self {
            key,
            dialect,
            endpoint,
            client,
        }
    }
}

/// Parse SpeechAce API v9 JSON into [`ScoreResult`].
pub fn parse_speechace_response(body: &str) -> anyhow::Result<ScoreResult> {
    let root: Value = serde_json::from_str(body)?;

    let status = root
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    if status != "success" {
        let detail = root
            .get("short_message")
            .or_else(|| root.get("detail_message"))
            .and_then(Value::as_str)
            .unwrap_or("unknown error");
        anyhow::bail!("SpeechAce status '{status}': {detail}");
    }

    let text_score = root
        .get("text_score")
        .ok_or_else(|| anyhow::anyhow!("SpeechAce response missing text_score"))?;

    let words = text_score
        .get("word_score_list")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let overall_score = text_score
        .get("speechace_score")
        .and_then(|s| s.get("pronunciation"))
        .and_then(Value::as_f64)
        .or_else(|| text_score.get("quality_score").and_then(Value::as_f64))
        .or_else(|| {
            let scores: Vec<f64> = words
                .iter()
                .filter_map(|w| w.get("quality_score").and_then(Value::as_f64))
                .collect();
            if scores.is_empty() {
                None
            } else {
                Some(scores.iter().sum::<f64>() / (scores.len() as f64))
            }
        })
        .ok_or_else(|| anyhow::anyhow!("SpeechAce response missing pronunciation score"))?;

    let mut phoneme_scores = Vec::new();
    for word in &words {
        if let Some(phones) = word.get("phone_score_list").and_then(Value::as_array) {
            for phone in phones {
                let Some(symbol) = phone.get("phone").and_then(Value::as_str) else {
                    continue;
                };
                if let Some(score) = phone.get("quality_score").and_then(Value::as_f64) {
                    phoneme_scores.push(PhonemeScore {
                        phoneme: symbol.to_owned(),
                        score,
                    });
                }
            }
        }
    }

    Ok(ScoreResult {
        overall_score,
        phoneme_scores,
    })
}

impl Scorer for SpeechAceScorer {
    fn name(&self) -> &'static str {
        "speechace"
    }

    fn score<'a>(
        &'a self,
        wav_bytes: &'a [u8],
        reference_word: &'a str,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<ScoreResult>> + Send + 'a>> {
        Box::pin(async move {
            let url = format!(
                "{}/api/scoring/text/v9/json",
                self.endpoint.trim_end_matches('/')
            );

            // Use an anonymized filename so local child labels are never sent to external APIs.
            let audio_part = Part::bytes(wav_bytes.to_vec())
                .file_name("sample.wav")
                .mime_str("audio/wav")
                .map_err(|err| anyhow::anyhow!("failed to build WAV multipart part: {err}"))?;

            let form = Form::new()
                .text("text", reference_word.to_owned())
                .text("no_mc", "1")
                .part("user_audio_file", audio_part);

            let response = self
                .client
                .post(&url)
                .query(&[
                    ("key", self.key.as_str()),
                    ("dialect", self.dialect.as_str()),
                ])
                .multipart(form)
                .send()
                .await
                .map_err(|err| {
                    anyhow::anyhow!("SpeechAce request failed: {}", err.without_url())
                })?;

            let status = response.status();
            let body = response.text().await.map_err(|err| {
                anyhow::anyhow!("SpeechAce response read failed: {}", err.without_url())
            })?;

            if !status.is_success() {
                let snippet: String = body.chars().take(200).collect();
                anyhow::bail!("SpeechAce HTTP {status}: {snippet}");
            }

            parse_speechace_response(&body)
        })
    }
}

fn non_empty_var<F>(lookup: &F, name: &str) -> Option<String>
where
    F: Fn(&str) -> Option<String>,
{
    lookup(name).filter(|v| !v.trim().is_empty())
}

/// Build enabled scorers from a variable lookup function, skipping providers without keys.
pub fn scorers_from_lookup<F>(client: reqwest::Client, lookup: F) -> Vec<Box<dyn Scorer>>
where
    F: Fn(&str) -> Option<String>,
{
    let mut scorers: Vec<Box<dyn Scorer>> = Vec::new();

    if let (Some(key), Some(region)) = (
        non_empty_var(&lookup, "AZURE_SPEECH_KEY"),
        non_empty_var(&lookup, "AZURE_SPEECH_REGION"),
    ) {
        let language =
            non_empty_var(&lookup, "AZURE_SPEECH_LANG").unwrap_or_else(|| "en-US".to_owned());
        let endpoint = non_empty_var(&lookup, "AZURE_SPEECH_ENDPOINT");
        scorers.push(Box::new(AzureScorer::new(
            key,
            region,
            language,
            endpoint,
            client.clone(),
        )));
    }

    if let Some(key) = non_empty_var(&lookup, "SPEECHACE_KEY") {
        let dialect =
            non_empty_var(&lookup, "SPEECHACE_DIALECT").unwrap_or_else(|| "en-us".to_owned());
        let endpoint = non_empty_var(&lookup, "SPEECHACE_ENDPOINT");
        scorers.push(Box::new(SpeechAceScorer::new(
            key, dialect, endpoint, client,
        )));
    }

    scorers
}

/// Build enabled scorers from process environment variables.
pub fn scorers_from_env(client: reqwest::Client) -> Vec<Box<dyn Scorer>> {
    scorers_from_lookup(client, |key| std::env::var(key).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn azure_header_encodes_valid_base64_json() {
        let encoded = build_azure_assessment_header("apple").unwrap();
        let decoded_bytes = STANDARD.decode(encoded).unwrap();
        let decoded: Value = serde_json::from_slice(&decoded_bytes).unwrap();
        assert_eq!(decoded["ReferenceText"], "apple");
        assert_eq!(decoded["Granularity"], "Phoneme");
        assert_eq!(decoded["PhonemeAlphabet"], "IPA");
        assert_eq!(decoded["GradingSystem"], "HundredMark");
    }

    #[test]
    fn parse_azure_nested_and_flat_responses() {
        let nested = r#"{
            "RecognitionStatus": "Success",
            "NBest": [{
                "PronunciationAssessment": { "AccuracyScore": 84.0, "PronScore": 86.5 },
                "Words": [{
                    "Word": "apple",
                    "Phonemes": [
                        { "Phoneme": "æ", "PronunciationAssessment": { "AccuracyScore": 91.0 } },
                        { "Phoneme": "p", "PronunciationAssessment": { "AccuracyScore": 78.0 } }
                    ]
                }]
            }]
        }"#;
        let parsed_nested = parse_azure_response(nested).unwrap();
        assert!((parsed_nested.overall_score - 86.5).abs() < 1e-9);
        assert_eq!(
            parsed_nested.phoneme_scores,
            vec![
                PhonemeScore {
                    phoneme: "æ".to_owned(),
                    score: 91.0
                },
                PhonemeScore {
                    phoneme: "p".to_owned(),
                    score: 78.0
                },
            ]
        );

        let flat = r#"{
            "RecognitionStatus": "Success",
            "NBest": [{
                "PronScore": 79.0,
                "Words": [{
                    "Word": "three",
                    "Phonemes": [{ "Phoneme": "θ", "AccuracyScore": 72.0 }]
                }]
            }]
        }"#;
        let parsed_flat = parse_azure_response(flat).unwrap();
        assert!((parsed_flat.overall_score - 79.0).abs() < 1e-9);
        assert_eq!(parsed_flat.phoneme_scores[0].phoneme, "θ");

        let no_match = r#"{"RecognitionStatus": "NoMatch"}"#;
        assert!(parse_azure_response(no_match).is_err());
    }

    #[test]
    fn parse_speechace_response_and_error_status() {
        let ok_json = r#"{
            "status": "success",
            "text_score": {
                "speechace_score": { "pronunciation": 88 },
                "word_score_list": [{
                    "word": "apple",
                    "quality_score": 88,
                    "phone_score_list": [
                        { "phone": "ae", "quality_score": 92 },
                        { "phone": "p", "quality_score": 84 }
                    ]
                }]
            }
        }"#;
        let res = parse_speechace_response(ok_json).unwrap();
        assert!((res.overall_score - 88.0).abs() < 1e-9);
        assert_eq!(
            res.phoneme_scores,
            vec![
                PhonemeScore {
                    phoneme: "ae".to_owned(),
                    score: 92.0
                },
                PhonemeScore {
                    phoneme: "p".to_owned(),
                    score: 84.0
                },
            ]
        );

        let fallback_json = r#"{
            "status": "success",
            "text_score": {
                "quality_score": 76.5,
                "word_score_list": []
            }
        }"#;
        assert!(
            (parse_speechace_response(fallback_json)
                .unwrap()
                .overall_score
                - 76.5)
                .abs()
                < 1e-9
        );

        let error_json = r#"{"status": "error", "short_message": "error_no_speech"}"#;
        assert!(parse_speechace_response(error_json).is_err());
    }

    #[test]
    fn scorers_from_lookup_skips_missing_or_partial_keys() {
        let client = reqwest::Client::new();
        assert!(scorers_from_lookup(client.clone(), |_| None).is_empty());

        let only_azure_key: HashMap<&str, &str> = [("AZURE_SPEECH_KEY", "k")].into();
        assert!(scorers_from_lookup(client.clone(), |k| only_azure_key
            .get(k)
            .map(|v| (*v).to_owned()))
        .is_empty());

        let both: HashMap<&str, &str> = [
            ("AZURE_SPEECH_KEY", "az-key"),
            ("AZURE_SPEECH_REGION", "southeastasia"),
            ("SPEECHACE_KEY", "sa-key"),
        ]
        .into();
        let scorers = scorers_from_lookup(client, |k| both.get(k).map(|v| (*v).to_owned()));
        let names: Vec<_> = scorers.iter().map(|s| s.name()).collect();
        assert_eq!(names, vec!["azure", "speechace"]);
    }
}

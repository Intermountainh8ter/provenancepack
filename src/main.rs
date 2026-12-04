//! provenancepack CLI — scaffold.

use clap::{Parser, Subcommand};
use provenancepack::{
    accusation_rate, likely_in, loss_ratio_signal, min_k_signal, score_signal, summarize_three,
    zlib_ratio_signal, SignalReport,
};

#[derive(Parser)]
#[command(
    name = "provenancepack",
    version,
    about = "Training-data provenance via membership inference"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Compute one of the three signals from pre-computed stats.
    LossRatio {
        #[arg(long)]
        original_loss: f64,
        #[arg(long)]
        paraphrase_loss: f64,
        #[arg(long, default_value_t = 0.8)]
        threshold: f64,
    },
    MinK {
        /// Path to a JSON file: {"token_log_probs": [f64, ...]}.
        token_log_probs: std::path::PathBuf,
        #[arg(long, default_value_t = 0.2)]
        k_frac: f64,
        #[arg(long, default_value_t = 0.8)]
        threshold: f64,
    },
    Zlib {
        #[arg(long)]
        zlib_entropy_bits: f64,
        #[arg(long)]
        nll_sum_nats: f64,
        #[arg(long, default_value_t = 0.8)]
        threshold: f64,
    },
    /// Score one signal against a known-out control bank per pre-reg
    /// §3 flagging rule. Bank is a JSON file: `{"signals": [f64, ...]}`.
    /// Prints the SignalReport. Exit codes: 0 LikelyIn, 1 NotIn,
    /// 2 BankTooSmall.
    ScoreSignal {
        /// The signal value (in [0,1]) for the target document.
        #[arg(long)]
        signal: f64,
        /// Path to a JSON file of control-bank signals.
        #[arg(long)]
        bank: std::path::PathBuf,
        #[arg(long, default_value_t = 0.75)]
        threshold: f64,
        #[arg(long, default_value_t = 0.05)]
        p_cutoff: f64,
    },
    /// Combine three per-signal reports under the pre-reg §5
    /// agreement-count rule. Input bundle: `{"loss_ratio": SignalReport,
    /// "min_k": SignalReport, "zlib": SignalReport}`. Exit codes:
    /// 0 no signals flagged, 1 one signal, 2 two or three signals,
    /// 3 any bank was too small (no absolute claim published).
    Summary {
        bundle: std::path::PathBuf,
    },
    /// Model-free simulation of the false-accusation rate of a canary
    /// bank of size n against a never-trained responder.
    BankSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long, value_delimiter = ',')]
        sizes: Vec<usize>,
        #[arg(long)]
        chance_hit: f64,
        #[arg(long)]
        threshold_frac: f64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of how many tail entries of a hash chain can be
    /// cut undetected when an anchor is published every N entries.
    TruncationSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        chain_len: usize,
        #[arg(long, value_delimiter = ',')]
        intervals: Vec<usize>,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of the share of fixed-size tail cuts left
    /// undetected with no anchor, a periodic anchor and a per-record anchor.
    TruncationShareSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        chain_len: usize,
        #[arg(long)]
        cut_len: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of the undetected share of a fixed-size tail cut
    /// as the external anchor interval varies.
    TruncationIntervalSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        chain_len: usize,
        #[arg(long)]
        cut_len: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of the share of manifests complete on four
    /// recorded-input fields and accepted by a strict re-derivation verifier.
    ManifestInputsSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of swap-in, drop and reorder edits on a
    /// five-stage hash-linked chain under chain-link and self-check verifiers.
    ChainEdit {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation counting hash evaluations to verify and localise
    /// one edited record on a hash-linked chain, by chain length.
    VerifyOps {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of a grace window: honest rejection against
    /// backdate acceptance.
    GraceSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of strict byte-equality against field-normalised
    /// rebuild verification: false-reject rate and tamper detection.
    RebuildSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of signer-identity policies: false reject of
    /// legitimate builds and false accept of impostors.
    IdentitySim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of a k-of-n witness quorum under independent
    /// outage: blocked-release rate and colluders needed, by k.
    QuorumSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation counting hash evaluations in a hash chain of
    /// Merkle batch roots, by batch size.
    HybridOps {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation counting hash evaluations for a Merkle tree
    /// versus the hash chain, by chain length.
    MerkleOps {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of one-byte tampers across a three-stage record
    /// chain under manifest-only, weight-file and full-chain verifiers.
    ChainTamper {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of per-session detection of records omitted
    /// before append, by chain, anchor and record-count witness.
    OmissionSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        session_len: usize,
        #[arg(long)]
        anchor_interval: usize,
        #[arg(long, value_delimiter = ',')]
        rates: Vec<f64>,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free simulation of a record-count witness that itself drops
    /// records: omission detection and false-alarm rate.
    LossyWitnessSim {
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        trials: usize,
        #[arg(long)]
        session_len: usize,
        #[arg(long, value_delimiter = ',')]
        rates: Vec<f64>,
        #[arg(long, value_delimiter = ',')]
        losses: Vec<f64>,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    Version,
}

#[derive(serde::Deserialize)]
struct Lps {
    token_log_probs: Vec<f64>,
}

#[derive(serde::Deserialize)]
struct Bank {
    signals: Vec<f64>,
}

#[derive(serde::Deserialize)]
struct SummaryBundle {
    loss_ratio: SignalReport,
    min_k: SignalReport,
    zlib: SignalReport,
}

fn print_signal(signal: f64, threshold: f64) {
    println!("signal    = {signal:.4}");
    println!("threshold = {threshold:.4}");
    println!(
        "verdict   = {}",
        if likely_in(signal, threshold) {
            "LIKELY IN"
        } else {
            "NOT IN"
        }
    );
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::LossRatio {
            original_loss,
            paraphrase_loss,
            threshold,
        } => {
            print_signal(loss_ratio_signal(original_loss, paraphrase_loss), threshold);
        }
        Cmd::MinK {
            token_log_probs,
            k_frac,
            threshold,
        } => {
            let lps: Lps = serde_json::from_str(&std::fs::read_to_string(&token_log_probs)?)?;
            print_signal(min_k_signal(&lps.token_log_probs, k_frac), threshold);
        }
        Cmd::Zlib {
            zlib_entropy_bits,
            nll_sum_nats,
            threshold,
        } => {
            print_signal(
                zlib_ratio_signal(zlib_entropy_bits, nll_sum_nats),
                threshold,
            );
        }
        Cmd::ScoreSignal {
            signal,
            bank,
            threshold,
            p_cutoff,
        } => {
            let b: Bank = serde_json::from_str(&std::fs::read_to_string(&bank)?)?;
            let r = score_signal(signal, &b.signals, threshold, p_cutoff);
            let verdict = r.verdict;
            println!("{}", serde_json::to_string_pretty(&r)?);
            use provenancepack::SignalVerdict::*;
            match verdict {
                LikelyIn => {}
                NotIn => std::process::exit(1),
                BankTooSmall => std::process::exit(2),
            }
        }
        Cmd::Summary { bundle } => {
            let b: SummaryBundle = serde_json::from_str(&std::fs::read_to_string(&bundle)?)?;
            let s = summarize_three(b.loss_ratio, b.min_k, b.zlib);
            let n = s.n_signals_flagged;
            let too_small = s.n_signals_bank_too_small;
            println!("{}", serde_json::to_string_pretty(&s)?);
            if too_small > 0 {
                std::process::exit(3);
            } else if n >= 2 {
                std::process::exit(2); // strong flag
            } else if n == 1 {
                std::process::exit(1); // single flag
            }
        }
        Cmd::BankSim {
            seed,
            trials,
            sizes,
            chance_hit,
            threshold_frac,
            out,
        } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let mut fpr = serde_json::Map::new();
            let mut degen = serde_json::Map::new();
            for &n in &sizes {
                let r = accusation_rate(n, chance_hit, threshold_frac, trials, &mut rng);
                let d = accusation_rate(n, 1.0, threshold_frac, trials, &mut rng);
                fpr.insert(n.to_string(), r.into());
                degen.insert(n.to_string(), d.into());
            }
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "false_accusation_rate_by_bank_size": fpr,
                "always_answer_accusation_rate_by_bank_size": degen,
                "params": {"trials": trials, "sizes": sizes, "chance_hit": chance_hit,
                           "threshold_frac": threshold_frac, "min_bank_size": provenancepack::MIN_BANK_SIZE},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "https://arxiv.org/pdf/2505.23001",
                        "license": "arXiv preprint, cited only; simulation uses no external data"}]
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&doc["false_accusation_rate_by_bank_size"])?
            );
        }
        Cmd::TruncationSim {
            seed,
            trials,
            chain_len,
            intervals,
            out,
        } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let mut means = serde_json::Map::new();
            for &n in &intervals {
                let m = provenancepack::truncation::mean_undetected_suffix(
                    chain_len, n, trials, &mut rng,
                );
                means.insert(n.to_string(), m.into());
            }
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "detection": {"undetected_suffix_mean_by_interval": means},
                "params": {"trials": trials, "chain_len": chain_len, "intervals": intervals},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "https://arxiv.org/abs/2609.01931",
                        "license": "arXiv preprint, cited only; simulation uses no external data"}]
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &doc["detection"]["undetected_suffix_mean_by_interval"]
                )?
            );
        }
        Cmd::TruncationShareSim {
            seed,
            trials,
            chain_len,
            cut_len,
            out,
        } => {
            use provenancepack::truncation::undetected_share;
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let mut by = serde_json::Map::new();
            for (name, iv) in [
                ("none", None),
                ("periodic_100", Some(100)),
                ("per_record", Some(1)),
            ] {
                let m = undetected_share(chain_len, cut_len, iv, trials, &mut rng);
                by.insert(name.to_string(), m.into());
            }
            let mut by_k = serde_json::Map::new();
            for k in [1usize, 10, 50, 100, 150] {
                let m = undetected_share(chain_len, k, Some(100), trials, &mut rng);
                by_k.insert(k.to_string(), m.into());
            }
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "truncation": {
                    "undetected_share_by_anchor": by,
                    "periodic_100_share_by_cut_len": by_k
                },
                "params": {"trials": trials, "chain_len": chain_len, "cut_len": cut_len},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "https://arxiv.org/abs/2609.01931",
                        "license": "arXiv preprint, cited only; simulation uses no external data"}]
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["truncation"])?);
        }
        Cmd::TruncationIntervalSim {
            seed,
            trials,
            chain_len,
            cut_len,
            out,
        } => {
            use provenancepack::truncation::undetected_share;
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let mut by = serde_json::Map::new();
            for iv in [10usize, 25, 50, 100, 200, 500] {
                let m = undetected_share(chain_len, cut_len, Some(iv), trials, &mut rng);
                by.insert(iv.to_string(), m.into());
            }
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "truncation": {"undetected_share_by_interval": by},
                "params": {"trials": trials, "chain_len": chain_len, "cut_len": cut_len},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "https://docs.typo3.org/p/netresearch/nr-vault/0.15/en-us/Developer/Adr/ADR-023-AuditHashChainHmac.html",
                        "license": "cited only; simulation uses no external data"}]
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["truncation"])?);
        }
        Cmd::ManifestInputsSim { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let mut complete = serde_json::Map::new();
            let mut strict = serde_json::Map::new();
            for rate in [0.0, 0.05, 0.10, 0.20, 0.30] {
                let d = provenancepack::manifestinputs::simulate(trials, rate, &mut rng);
                let key = format!("{:.2}", rate);
                complete.insert(key.clone(), d.complete.into());
                strict.insert(key, d.strict_accept.into());
            }
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "manifest": {
                    "complete_share_by_missing_rate": complete,
                    "strict_accept_share_by_missing_rate": strict,
                    "accept_all_share": 1.0,
                    "reject_all_share": 0.0,
                },
                "params": {"trials": trials, "fields": 4},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["manifest"])?);
        }
        Cmd::ChainEdit { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let d = provenancepack::chainedit::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "detection": {
                    "chain_link_detect_rate": d.chain_link,
                    "self_check_detect_rate": d.self_check,
                    "chain_link_detect_rate_swap_in": d.chain_link_by_edit[0],
                    "chain_link_detect_rate_drop": d.chain_link_by_edit[1],
                    "chain_link_detect_rate_reorder": d.chain_link_by_edit[2],
                },
                "params": {"trials": trials, "stages": provenancepack::chainedit::STAGES,
                           "trials_by_edit": d.trials_by_edit},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["detection"])?);
        }
        Cmd::VerifyOps { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let rs = provenancepack::verifyops::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let mut by_len = serde_json::Map::new();
            for r in &rs {
                by_len.insert(
                    r.n.to_string(),
                    serde_json::json!({
                        "full_unedited": r.full_unedited,
                        "localise_linear_mean": r.localise_linear_mean,
                        "localise_checkpointed_mean": r.localise_checkpointed_mean,
                        "localise_correct_share": r.localise_correct_share,
                    }),
                );
            }
            let doc = serde_json::json!({
                "verify_ops": {"by_chain_length": by_len},
                "params": {"trials": trials,
                           "checkpoint_every": provenancepack::verifyops::CHECKPOINT_EVERY},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["verify_ops"])?);
        }
        Cmd::GraceSim { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let r = provenancepack::gracesim::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let sweep: Vec<serde_json::Value> = r
                .sweep
                .iter()
                .map(|w| serde_json::json!({
                    "window_s": w.window_s,
                    "honest_reject_rate": w.honest_reject_rate,
                    "backdate_accept_rate": w.backdate_accept_rate,
                }))
                .collect();
            let doc = serde_json::json!({
                "grace_sweep": {
                    "p99_window_s": r.p99_window_s,
                    "honest_reject_rate_at_p99_window": r.at_p99.honest_reject_rate,
                    "backdate_accept_rate_at_p99_window": r.at_p99.backdate_accept_rate,
                    "by_window": sweep,
                },
                "params": {"trials": trials,
                           "median_s": provenancepack::gracesim::MEDIAN_S,
                           "sigma": provenancepack::gracesim::SIGMA,
                           "max_backdate_s": provenancepack::gracesim::MAX_BACKDATE_S},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["grace_sweep"])?);
        }
        Cmd::RebuildSim { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let r = provenancepack::rebuildsim::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "false_reject_rate": {
                    "strict": r.strict_false_reject,
                    "normalised": r.normalised_false_reject,
                },
                "tamper_detected_rate": {
                    "timestamp_only": {
                        "strict": r.strict_tamper_ts_detected,
                        "normalised": r.normalised_tamper_ts_detected,
                    },
                    "body": {
                        "strict": r.strict_tamper_body_detected,
                        "normalised": r.normalised_tamper_body_detected,
                    },
                },
                "params": {"trials": trials,
                           "nondeterministic_share": provenancepack::rebuildsim::NONDETERMINISTIC_SHARE},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["false_reject_rate"])?);
        }
        Cmd::IdentitySim { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let r = provenancepack::identitysim::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "false_reject_rate": {
                    "caller_pinned": r.false_reject[0],
                    "called_pinned": r.false_reject[1],
                    "wildcard": r.false_reject[2],
                },
                "false_accept_rate": {
                    "caller_pinned": r.false_accept[0],
                    "called_pinned": r.false_accept[1],
                    "wildcard": r.false_accept[2],
                },
                "params": {"trials": trials,
                           "reusable_share": provenancepack::identitysim::REUSABLE_SHARE,
                           "wildcard_ref_share": provenancepack::identitysim::WILDCARD_REF_SHARE},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["false_accept_rate"])?);
        }
        Cmd::QuorumSim { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let rs = provenancepack::quorumsim::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let by_k: Vec<serde_json::Value> = rs
                .iter()
                .map(|r| serde_json::json!({
                    "k": r.k,
                    "blocked_rate": r.blocked_rate,
                    "colluders_to_forge": r.colluders_to_forge,
                }))
                .collect();
            let n = provenancepack::quorumsim::N_WITNESSES;
            let doc = serde_json::json!({
                "quorum_sweep": {
                    "blocked_rate_all_of_n": rs[n - 1].blocked_rate,
                    "blocked_rate_3_of_5": rs[2].blocked_rate,
                    "colluders_all_of_n": rs[n - 1].colluders_to_forge,
                    "colluders_3_of_5": rs[2].colluders_to_forge,
                    "by_k": by_k,
                },
                "params": {"trials": trials,
                           "n_witnesses": n,
                           "p_outage": provenancepack::quorumsim::P_OUTAGE},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["quorum_sweep"])?);
        }
        Cmd::HybridOps { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let rs = provenancepack::hybridops::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let mut by_b = serde_json::Map::new();
            for r in &rs {
                by_b.insert(
                    r.b.to_string(),
                    serde_json::json!({
                        "single_entry_mean": r.single_entry_mean,
                        "full_verify_hashes": r.full_verify_hashes,
                        "localise_mean": r.localise_mean,
                        "localise_correct_share": r.localise_correct_share,
                    }),
                );
            }
            let doc = serde_json::json!({
                "hybrid": {"chain_length": provenancepack::hybridops::LENGTH, "by_batch_size": by_b},
                "params": {"trials": trials},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["hybrid"])?);
        }
        Cmd::MerkleOps { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let rs = provenancepack::merkleops::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let mut by_len = serde_json::Map::new();
            for r in &rs {
                by_len.insert(
                    r.n.to_string(),
                    serde_json::json!({
                        "single_entry_hashes": r.single_entry_hashes,
                        "full_verify_hashes": r.full_verify_hashes,
                        "localise_mean": r.localise_mean,
                        "localise_correct_share": r.localise_correct_share,
                        "chain_single_mean": r.chain_single_mean,
                        "chain_full": r.chain_full,
                    }),
                );
            }
            let doc = serde_json::json!({
                "merkle": {"by_chain_length": by_len},
                "params": {"trials": trials},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["merkle"])?);
        }
        Cmd::ChainTamper { seed, trials, out } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let d = provenancepack::chaintamper::simulate(trials, &mut rng);
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "tamper": {
                    "detected_fraction_manifest_only": d.manifest_only,
                    "detected_fraction_weight_file": d.weight_file,
                    "detected_fraction_full_chain": d.full_chain,
                },
                "params": {"trials": trials},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": []
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["tamper"])?);
        }
        Cmd::OmissionSim {
            seed,
            trials,
            session_len,
            anchor_interval,
            rates,
            out,
        } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let by =
                |f: fn(&provenancepack::omission::Detection) -> f64| (serde_json::Map::new(), f);
            let (mut chain_only, f1) = by(|d| d.chain_only);
            let (mut chain_anchor, f2) = by(|d| d.chain_anchor);
            let (mut count, f3) = by(|d| d.count_witness);
            let (mut swap, f4) = by(|d| d.count_witness_swap);
            let (mut base, f5) = by(|d| d.baseline);
            for &r in &rates {
                let d = provenancepack::omission::simulate(
                    session_len,
                    anchor_interval,
                    r,
                    trials,
                    &mut rng,
                );
                let k = r.to_string();
                chain_only.insert(k.clone(), f1(&d).into());
                chain_anchor.insert(k.clone(), f2(&d).into());
                count.insert(k.clone(), f3(&d).into());
                swap.insert(k.clone(), f4(&d).into());
                base.insert(k, f5(&d).into());
            }
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "detection": {
                    "chain_only_by_rate": chain_only,
                    "chain_anchor_by_rate": chain_anchor,
                    "count_witness_by_rate": count,
                    "count_witness_swap_by_rate": swap,
                    "baseline_by_rate": base
                },
                "params": {"trials": trials, "session_len": session_len,
                    "anchor_interval": anchor_interval, "rates": rates},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "https://datatracker.ietf.org/doc/html/draft-sharif-agent-audit-trail-06",
                        "license": "IETF draft, cited only; simulation uses no external data"}]
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["detection"])?);
        }
        Cmd::LossyWitnessSim {
            seed,
            trials,
            session_len,
            rates,
            losses,
            out,
        } => {
            let t0 = std::time::Instant::now();
            let started = utc_now();
            let mut rng = provenancepack::Xorshift64::new(seed);
            let (mut det, mut fa, mut base) = (
                serde_json::Map::new(),
                serde_json::Map::new(),
                serde_json::Map::new(),
            );
            for &l in &losses {
                let (mut dm, mut fm, mut bm) = (
                    serde_json::Map::new(),
                    serde_json::Map::new(),
                    serde_json::Map::new(),
                );
                for &r in &rates {
                    let c =
                        provenancepack::lossywitness::simulate(session_len, r, l, trials, &mut rng);
                    dm.insert(r.to_string(), c.detection.into());
                    fm.insert(r.to_string(), c.false_alarm.into());
                    bm.insert(r.to_string(), c.baseline.into());
                }
                det.insert(l.to_string(), dm.into());
                fa.insert(l.to_string(), fm.into());
                base.insert(l.to_string(), bm.into());
            }
            let argv: Vec<String> = std::env::args().skip(1).collect();
            let doc = serde_json::json!({
                "detection": {
                    "count_witness_by_loss_and_rate": det,
                    "false_alarm_by_loss_and_rate": fa,
                    "baseline_by_loss_and_rate": base
                },
                "params": {"trials": trials, "session_len": session_len,
                    "rates": rates, "losses": losses},
                "provenance": {
                    "started_at": started,
                    "seeds": [seed],
                    "command": format!("provenancepack {}", argv.join(" ")),
                    "hardware": "cpu, single thread",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "https://datatracker.ietf.org/doc/html/draft-sharif-agent-audit-trail-06",
                        "license": "IETF draft, cited only; simulation uses no external data"}]
                }
            });
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
            println!("{}", serde_json::to_string_pretty(&doc["detection"])?);
        }
        Cmd::Version => println!("provenancepack {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}

fn utc_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // civil-from-days (Howard Hinnant)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

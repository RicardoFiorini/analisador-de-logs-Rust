use clap::Parser;
use rayon::prelude::*;
use regex::Regex;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::time::Instant;

// lazy_static! garante que a regex seja compilada apenas uma vez, na primeira vez que for usada.
// Isso é uma otimização crucial de performance para evitar recompilar a regex para cada linha do log.
lazy_static::lazy_static! {
    static ref LOG_REGEX: Regex = Regex::new(
        r"^(?P<timestamp>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}) \[(?P<level>\w+)\] - (?P<message>.*?)(?: \(response_time=(?P<response_time>\d+)ms\))?$"
    ).unwrap();
}

/// Define a estrutura para os argumentos da linha de comando usando clap.
/// Isso cria automaticamente uma CLI com --help, validação de argumentos, etc.
#[derive(Parser, Debug)]
#[clap(author = "Ricardo Fiorini Cuato", version, about = "Analisador de Logs de Alta Performance em Rust")]
struct Cli {
    /// O caminho para o arquivo de log a ser analisado.
    #[clap(short, long, value_parser)]
    log_file: PathBuf,

    /// Número de erros mais comuns a serem exibidos.
    #[clap(short, long, default_value_t = 5)]
    top_n: usize,
}

/// Estrutura para armazenar os dados de uma única entrada de log parseada.
#[derive(Debug, Clone)]
struct LogEntry {
    level: String,
    message: String,
    response_time: Option<u64>,
}

/// Estrutura para agregar os resultados da análise.
/// É importante que ela possa ser combinada (merged) a partir de diferentes threads.
#[derive(Debug, Default)]
struct AnalysisResult {
    total_lines: u64,
    failed_parses: u64,
    level_counts: HashMap<String, u64>,
    error_messages: HashMap<String, u64>,
    total_response_time: u64,
    response_time_count: u64,
}

impl AnalysisResult {
    /// Combina dois resultados de análise em um só. Essencial para o `reduce` do Rayon.
    fn merge(&mut self, other: Self) {
        self.total_lines += other.total_lines;
        self.failed_parses += other.failed_parses;

        for (level, count) in other.level_counts {
            *self.level_counts.entry(level).or_insert(0) += count;
        }
        for (msg, count) in other.error_messages {
            *self.error_messages.entry(msg).or_insert(0) += count;
        }

        self.total_response_time += other.total_response_time;
        self.response_time_count += other.response_time_count;
    }
}

fn main() {
    let cli = Cli::parse();
    let start_time = Instant::now();

    println!("Analisando o arquivo: {:?}", cli.log_file);

    let file = match File::open(&cli.log_file) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Erro ao abrir o arquivo {:?}: {}", cli.log_file, e);
            return;
        }
    };

    // BufReader melhora a performance de I/O lendo o arquivo em blocos maiores.
    let reader = BufReader::new(file);

    // A MÁGICA DO PARALELISMO ACONTECE AQUI!
    // 1. `reader.lines()`: Cria um iterador sobre as linhas do arquivo.
    // 2. `.par_bridge()`: Converte o iterador sequencial em um iterador paralelo (fornecido pelo Rayon).
    // 3. `.map()`: Executa uma operação em cada linha em paralelo. Cada thread parseia um subconjunto de linhas.
    // 4. `.reduce()`: Combina os resultados parciais de cada thread em um único `AnalysisResult`.
    let final_result = reader
        .lines()
        .par_bridge()
        .map(|line| {
            let mut result = AnalysisResult::default();
            result.total_lines = 1;

            if let Ok(l) = line {
                if let Some(captures) = LOG_REGEX.captures(&l) {
                    let level = captures.name("level").unwrap().as_str().to_string();
                    let message = captures.name("message").unwrap().as_str().to_string();
                    
                    *result.level_counts.entry(level.clone()).or_insert(0) += 1;

                    if level == "ERROR" {
                        *result.error_messages.entry(message).or_insert(0) += 1;
                    }
                    
                    if let Some(time_match) = captures.name("response_time") {
                        if let Ok(time) = time_match.as_str().parse::<u64>() {
                            result.total_response_time += time;
                            result.response_time_count += 1;
                        }
                    }
                } else {
                    result.failed_parses = 1;
                }
            } else {
                result.failed_parses = 1;
            }
            result
        })
        .reduce(AnalysisResult::default, |mut acc, res| {
            acc.merge(res);
            acc
        });

    print_results(&final_result, cli.top_n, start_time);
}

/// Formata e imprime os resultados da análise de forma clara.
fn print_results(result: &AnalysisResult, top_n: usize, start_time: Instant) {
    let duration = start_time.elapsed();
    
    println!("\n--- Resultados da Análise ---");
    println!("Tempo de execução: {:.2?}", duration);
    println!("Total de linhas processadas: {}", result.total_lines);
    println!("Linhas com falha no parse: {}", result.failed_parses);

    println!("\nFrequência de Eventos por Nível:");
    for (level, count) in &result.level_counts {
        println!("- {}: {}", level, count);
    }

    if result.response_time_count > 0 {
        let avg_time = result.total_response_time as f64 / result.response_time_count as f64;
        println!("\nAnálise de Tempo de Resposta:");
        println!("- Média: {:.2}ms", avg_time);
    }
    
    if !result.error_messages.is_empty() {
        println!("\nTop {} Erros Mais Comuns:", top_n);
        let mut sorted_errors: Vec<_> = result.error_messages.iter().collect();
        sorted_errors.sort_by(|a, b| b.1.cmp(a.1));

        for (msg, count) in sorted_errors.iter().take(top_n) {
            println!("- ({} ocorrências) {}", count, msg);
        }
    } else {
        println!("\nNenhuma mensagem de erro encontrada.");
    }

    println!("\n--- Fim do Relatório ---");
}
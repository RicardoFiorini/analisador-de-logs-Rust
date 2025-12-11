# Analisador de Logs de Alta Performance em Rust

Este é um analisador de logs de nível profissional, construído em Rust, projetado para processar grandes volumes de dados de forma rápida e eficiente. O projeto utiliza processamento paralelo para maximizar o uso de recursos de hardware e fornece insights valiosos sobre a frequência de eventos, padrões de erro e métricas de performance como tempo de resposta.

## Funcionalidades

-   **Processamento Paralelo**: Utiliza a biblioteca `rayon` para analisar arquivos de log massivos em uma fração do tempo de uma abordagem sequencial.
-   **Parsing com Regex**: Emprega expressões regulares para extrair dados estruturados de forma robusta e flexível.
-   **Interface de Linha de Comando (CLI)**: Construído com `clap` para uma experiência de usuário profissional, com argumentos e flags.
-   **Análise Agregada**: Fornece um resumo claro com:
    -   Contagem de logs por nível (`INFO`, `WARN`, `ERROR`, etc.).
    -   Estatísticas sobre tempo de resposta (média).
    -   Ranking dos "Top N" erros mais frequentes.
-   **Performance Otimizada**: Utiliza técnicas como `BufReader` para I/O eficiente e `lazy_static` para compilação única da regex.

## Arquitetura e Conceitos de Nível Pleno

Este projeto vai além de um simples script, aplicando conceitos importantes para o desenvolvimento de software robusto:

1.  **Concorrência e Paralelismo com `rayon`**: Em vez de ler o arquivo linha por linha em uma única thread, `par_bridge()` converte o iterador de linhas em um iterador paralelo. O Rayon gerencia um *thread pool* e distribui o trabalho de processar as linhas entre os núcleos da CPU. A função `reduce` é usada para combinar os resultados parciais de cada thread de forma segura e eficiente.
2.  **Parsing Robusto com `regex` e `lazy_static`**: A expressão regular é a ferramenta ideal para extrair dados de texto semi-estruturado. Ao declará-la dentro de um `lazy_static!`, garantimos que a compilação, que é um processo custoso, ocorra apenas uma vez, melhorando drasticamente a performance em arquivos grandes.
3.  **CLI Profissional com `clap`**: O uso do `clap` com sua macro `derive` transforma uma simples struct em uma interface de linha de comando completa. Isso demonstra a habilidade de construir ferramentas que são fáceis de usar e integrar em scripts de automação.
4.  **Estrutura de Dados Eficiente**: O uso de `HashMap` é a escolha ideal para agregar contagens de eventos, pois oferece inserção e busca com complexidade média de O(1). A struct `AnalysisResult` foi projetada para ser facilmente combinável, um requisito para operações de `reduce` paralelas.

## Como Usar

### Pré-requisitos

-   [Rust e Cargo](https://www.rust-lang.org/tools/install) instalados.
-   Um arquivo de log para analisar.

### Passos para Execução

1.  **Clone o repositório:**
    ```sh
    git clone <URL_DO_SEU_REPOSITÓRIO>
    cd log-analyzer-pro
    ```

2.  **Crie um arquivo de log de exemplo (`sample.log`):**
    ```log
    2025-08-14 22:10:01 [INFO] - User 'admin' logged in successfully from ip=192.168.1.1
    2025-08-14 22:10:05 [INFO] - Service 'payment_processor' started. (response_time=55ms)
    2025-08-14 22:10:06 [WARN] - High memory usage detected: 85%
    2025-08-14 22:10:08 [ERROR] - Failed to connect to database: Connection refused
    2025-08-14 22:10:10 [INFO] - Data processing complete. (response_time=120ms)
    2025-08-14 22:10:12 [ERROR] - Failed to connect to database: Connection refused
    2025-08-14 22:10:15 [FATAL] - Unrecoverable error in critical component.
    2025-08-14 22:10:18 [ERROR] - Timeout while fetching data from API 'users_api'
    ```

3.  **Compile e execute o analisador:**
    Execute em modo de *release* para obter a máxima performance.

    ```sh
    cargo run --release -- --log-file sample.log --top-n 3
    ```
    -   `--release`: Flag do Cargo para compilar com otimizações.
    -   `--`: Separa os argumentos do Cargo dos argumentos do seu programa.
    -   `--log-file sample.log`: Aponta para o seu arquivo de log.
    -   `--top-n 3`: Pede para exibir os 3 erros mais comuns.

### Saída Esperada
```
--- Resultados da Análise ---
Tempo de execução: 1.5ms
Total de linhas processadas: 8
Linhas com falha no parse: 0

Frequência de Eventos por Nível:
- INFO: 3
- WARN: 1
- FATAL: 1
- ERROR: 3

Análise de Tempo de Resposta:
- Média: 87.50ms

Top 3 Erros Mais Comuns:
- (2 ocorrências) Failed to connect to database: Connection refused
- (1 ocorrências) Timeout while fetching data from API 'users_api'

--- Fim do Relatório ---
```

## Autor

Este projeto foi desenvolvido por **Ricardo Fiorini Cuato**.

-   **GitHub**: [github.com/RicardoFiorini](https://github.com/RicardoFiorini)
-   **LinkedIn**: [linkedin.com/in/ricardofiorini](https://www.linkedin.com/in/ricardofiorini/)
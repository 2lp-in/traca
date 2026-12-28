# Contrato da Traça com o manifesto das automações do Cafofo

Documento permanente do contrato entre a **Traça** e o protocolo de automações
do Cafofo (protocolo-pai: cafofo#147; padrão de manifesto: spec-18 do
tatupeba#49). Este documento é a v1 do contrato da Traça sobre o manifesto v1.
Os tipos Rust deste contrato vivem em `src/contrato.rs`; o teste de contrato
contra o pacote de exemplo vive em `tests/contrato_manifesto.rs`, com o pacote
em `tests/fixtures/pacote-exemplo/`.

## Papéis

- **Cafofo** é o dono das pastas e quem despacha: recebe o pacote na entrada
  da automação, entrega o conteúdo à Traça pela entrada padronizada, recolhe a
  saída, pousa os sidecars junto do documento original e indexa o `.md`
  (a busca é do Cafofo — spec 3 do Cafofo, FTS5).
- **Traça** é função pura na borda: recebe um pacote (manifesto + arquivos) e
  devolve um **recibo** + os **sidecars** produzidos. A Traça nunca acessa o
  Cafofo nem o sistema de arquivos dele, não guarda acervo, não tem índice
  nem busca próprios.
- Disparo é **só** pela pasta de automação (D3). Pedido avulso ("processa
  este aqui") gera o mesmo pacote, pelo mesmo caminho — não existe atalho
  nem varredura silenciosa.

## O pacote

```text
<pacote>/
  manifest.json      ← o envelope de entrada (abaixo)
  <arquivos...>      ← cada arquivo declarado num item, pelo nome exato
  recibo.json        ← escrito pela Traça ao processar (abaixo)
  <sidecars...>      ← escritos pela Traça, declarados no recibo
```

- O nome da pasta é livre; a identidade do pacote é o `submissionId`.
- Arquivo presente e **não declarado** em nenhum item (fora `manifest.json`
  e os arquivos de saída da Traça) invalida o pacote
  (`ERR_MANIFEST_ARQUIVO_NAO_DECLARADO`): pacote limpo, sem sobra silenciosa.
- Processado, o pacote **é movido, nunca apagado**: sai da entrada e pousa em
  processados, com o `recibo.json` e os sidecars dentro.
- **Sem recibo, nenhuma entrega se considera feita** (cafofo#147).

## Envelope de entrada

O envelope é o do padrão de manifesto de submissão do Cafofo v1 (spec-18),
sem tirar nem pôr:

| Campo | Tipo | Obrigatório | Significado |
| --- | --- | --- | --- |
| `manifestVersion` | string | sim | Versão do padrão: `"1"`. |
| `submissionId` | string (UUID) | sim | Identidade única do pacote; chave de idempotência. |
| `submittedBy` | string | sim | Quem submete (ex.: `"blau"`). |
| `converter` | objeto | sim | Quem produziu o manifesto: `{ "name": string, "version": string }`. |
| `submittedAt` | string (ISO 8601 com fuso) | sim | Quando o pacote foi montado. |
| `items` | array de itens | sim | Ao menos 1 item-documento. |

Campo desconhecido no envelope, no item ou no arquivo é erro
(`ERR_MANIFEST_CAMPO_DESCONHECIDO`): nada de extensão silenciosa — campo
novo só entra por nova versão do padrão/contrato (ver Versionamento).

## Item-documento

Na Traça, um item é **um documento lógico** a ler. As várias fotos/scans do
mesmo documento são os arquivos de **um** item: é entre elas que a esteira
agrupa duplicatas e vota leituras (etapa 2 da esteira, desenho-mãe
cafofo#146).

| Campo | Tipo | Obrigatório | Significado |
| --- | --- | --- | --- |
| `id` | string | sim | Rótulo local do item dentro do pacote; único no pacote. |
| `files` | array de arquivos | sim (≥1) | Capturas do documento, ver abaixo. |
| `expectedType` | string | não | Tipo esperado: o slug do modelo declarativo (ex.: `"ordem-de-servico"`). Ausente = só a camada genérica roda, e o documento estreia como genérico (D4). |
| `language` | string | não | Idioma esperado do documento (ex.: `"pt-BR"`). |
| `note` | string | não | Nota livre de proveniência/curadoria. |

### Arquivo do item

| Campo | Tipo | Obrigatório | Significado |
| --- | --- | --- | --- |
| `file` | string | sim | Nome exato do arquivo dentro da pasta do pacote (sem subpastas). |
| `role` | string | sim | `principal` (a captura de referência do documento; **exatamente 1 por item**) ou `complemento` (ângulo/repetição da mesma captura). |
| `sizeBytes` | inteiro | sim | Tamanho exato em bytes. |
| `sha256` | string | sim | SHA-256 do arquivo, hexadecimal minúsculo (64 caracteres). |
| `contentType` | string | não | Tipo de mídia quando conhecido (ex.: `"image/jpeg"`, `"application/pdf"`). |

## Validação fail-fast

A Traça valida o pacote **inteiro antes de ler qualquer documento**.
Pacote inválido = **nada lido, nenhum item parcial**, e o motivo vai no
recibo (status `recusado`). Erro é objeto
`{ "code", "field", "item", "message" }` — código nomeado, campo violado,
item (quando for de item) e mensagem legível.

Erros do envelope e da estrutura, herdados da spec-18:

| Código | Campo violado | Significado |
| --- | --- | --- |
| `ERR_MANIFEST_JSON_INVALIDO` | `manifest.json` | O arquivo não é JSON válido. |
| `ERR_MANIFEST_VERSAO_NAO_SUPORTADA` | `manifestVersion` | Versão do padrão que a Traça não implementa. |
| `ERR_MANIFEST_CAMPO_DESCONHECIDO` | (o campo) | Campo fora deste contrato, no envelope, no item ou no arquivo. |
| `ERR_MANIFEST_CAMPO_AUSENTE` | (o campo) | Campo obrigatório ausente ou vazio. |
| `ERR_MANIFEST_SUBMISSION_ID_INVALIDO` | `submissionId` | Não é um UUID. |
| `ERR_MANIFEST_SEM_ITENS` | `items` | Lista de itens vazia. |
| `ERR_MANIFEST_ITEM_ID_DUPLICADO` | `items[].id` | Dois itens com o mesmo `id` no pacote. |
| `ERR_MANIFEST_ITEM_SEM_PRINCIPAL` | `items[].files` | Item sem exatamente 1 arquivo `principal`. |
| `ERR_MANIFEST_ARQUIVO_AUSENTE` | `items[].files[].file` | Arquivo declarado não está na pasta do pacote. |
| `ERR_MANIFEST_ARQUIVO_TAMANHO_DIVERGENTE` | `items[].files[].sizeBytes` | Tamanho real ≠ declarado. |
| `ERR_MANIFEST_ARQUIVO_HASH_DIVERGENTE` | `items[].files[].sha256` | SHA-256 real ≠ declarado. |
| `ERR_MANIFEST_ARQUIVO_NAO_DECLARADO` | (o arquivo) | Arquivo na pasta fora do manifesto. |

Erros próprios da Traça:

| Código | Campo violado | Significado |
| --- | --- | --- |
| `ERR_TRACA_ITEM_SEM_ARQUIVOS` | `items[].files` | Item sem nenhum arquivo declarado. |
| `ERR_TRACA_ARQUIVO_PAPEL_DESCONHECIDO` | `items[].files[].role` | Papel fora de `principal`/`complemento`. |
| `ERR_TRACA_HASH_MALFORMADO` | `items[].files[].sha256` | SHA-256 declarado não é hexadecimal minúsculo de 64 caracteres. |

Os erros de conferência contra os bytes reais (`ARQUIVO_AUSENTE`,
`TAMANHO_DIVERGENTE`, `HASH_DIVERGENTE`, `ARQUIVO_NAO_DECLARADO`) são
verificados por quem monta e por quem despacha o pacote, sobre os bytes;
os tipos deste contrato validam a estrutura e o declarado. Os códigos são
os mesmos nos dois lados.

## Recibo (saída)

Ao processar (ou recusar) um pacote, a Traça devolve o recibo — que o
Cafofo grava como `recibo.json` **na pasta do pacote**:

| Campo | Significado |
| --- | --- |
| `submissionId` | O do envelope processado. |
| `consumer` | Quem processou: `{ "name": "traca", "version": string }`. |
| `processedAt` | ISO 8601 com fuso. |
| `status` | `aceito` (tudo lido, sem revisão pendente), `revisao` (lido, com itens aguardando revisão), `recusado` (validação falhou, nada lido) ou `parcial` (falha no meio — itens já lidos constam, o pacote volta pra fila pros restantes). |
| `items` | Por item: `{ "id", "status", "sidecars", "review", "errors" }` — ver abaixo. |
| `errors` | Erros de pacote (validação do envelope), quando `status: recusado`. |

Item do recibo:

| Campo | Significado |
| --- | --- |
| `id` | O `id` do item no manifesto. |
| `status` | `lido` (leitura completa, sem revisão), `revisao` (lido, aguardando revisão nomeada) ou `recusado` (não lido). |
| `sidecars` | Nomes exatos dos arquivos devolvidos pra este item (vazio quando recusado). |
| `review` | Lista de revisão nomeada (D7), ver abaixo. Vazia quando `status: lido`. |
| `errors` | Objetos de erro nomeados, quando o item foi recusado. |

### Revisão nomeada (D7)

O que não valida **não some nem é chutado**: cai nomeado na revisão, dentro
do próprio pacote. Cada entrada de `review` tem:

| Campo | Significado |
| --- | --- |
| `field` | O campo ou a linha apontada (ex.: `"items[0].campos.cnpjEmissor"`, ou a linha da tabela). |
| `reason` | Motivo nomeado, em código (ex.: `DIGITO_VERIFICADOR_INVALIDO`, `SOMA_DIVERGENTE`, `CAMPO_OBRIGATORIO_AUSENTE`, `CONFIANCA_BAIXA`, `MANUSCRITO_NAO_LEGIVEL`). O catálogo de motivos cresce com os tickets de validação; o formato é este. |
| `excerpt` | O trecho que o OCR leu, verbatim — é contra ele que a correção decide. |
| `confidence` | Confiança do motor no trecho (0.0–1.0), quando houver; ausente quando a leitura não tem placar. |

A correção é a edição do próprio sidecar `.json` (que pousa em rascunho com
status de revisão), e a ressubmissão do pacote promove os sidecars. O par
rascunho × corrigido é guardado: o diff é o dado de avaliação do alpha
(ticket próprio no plano).

## Sidecars (anexos devolvidos)

Por item lido, a Traça devolve — sempre declarados no `sidecars` do item no
recibo, com nomes derivados do arquivo `principal` do item:

| Arquivo | Papel |
| --- | --- |
| `<principal>.json` | Sidecar canônico: a estrutura extraída (é o que a máquina lê; em revisão, é o rascunho editável da D7). |
| `<principal>.md` | Projeção legível do sidecar: é ele que o Cafofo indexa no FTS5. |
| `<principal>-texto.pdf` | Só quando a entrada é foto/scan: o documento com camada de texto embutida. |

`<principal>` é o nome do arquivo principal **sem a extensão de captura**:
`foto-os-1554-1.jpg` → `foto-os-1554-1.json`, `foto-os-1554-1.md`,
`foto-os-1554-1-texto.pdf`. O arquivo original nunca é tocado; índice e
banco do Cafofo são cache reconstruível dos sidecars (D2). O conteúdo
interno dos sidecars (campos extraídos, projeção) é dos tickets da esteira
e da camada genérica — este contrato fixa nome, papel e declaração no
recibo.

## Idempotência

Pacote com `submissionId` já processado com sucesso **não é reprocessado**:
o reenvio devolve o recibo original, sem reler documento nenhum.

## Versionamento

- `manifestVersion` é a versão do **padrão de submissão** (`"1"`), não da
  Traça. A Traça recusa versão que não implementa
  (`ERR_MANIFEST_VERSAO_NAO_SUPORTADA`), sem fallback silencioso.
- Este contrato é a **v1 do contrato da Traça** sobre o manifesto v1.
  Mudança incompatível (campo removido/ressignificado, vocabulário
  alterado) sobe a versão do contrato e exige documento de upgrade próprio;
  campo novo, mesmo opcional, só entra por nova versão — a v1 recusa campo
  desconhecido justamente pra nenhum dialeto nascer.

## Exemplo completo e válido

Pacote de exemplo em `tests/fixtures/pacote-exemplo/` — um item, a OS 1554
da Oficina João (a do spike de 2026-12-25), com 3 fotos simuladas do mesmo
documento e tamanhos/SHA-256 reais dos arquivos da fixture. O
`recibo.json` da fixture é o recibo correspondente a uma leitura com um
item de revisão (o CNPJ lido com dígito errado, como no spike).

```json
{
  "manifestVersion": "1",
  "submissionId": "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554aa",
  "submittedBy": "blau",
  "converter": { "name": "cafofo-automacoes", "version": "1.0.0" },
  "submittedAt": "2026-12-27T20:15:00-03:00",
  "items": [
    {
      "id": "os-1554",
      "expectedType": "ordem-de-servico",
      "language": "pt-BR",
      "note": "Ordem de servico da Oficina Joao (Fusca LXI4G97); 3 fotos do mesmo documento, tiradas em angulos diferentes.",
      "files": [
        {
          "file": "foto-os-1554-1.jpg",
          "role": "principal",
          "sizeBytes": 80,
          "sha256": "63ef8c4c907eaae4f07e6545c6a9d4c1247c2b0a411f44d7ef853f5bbb660538",
          "contentType": "image/jpeg"
        },
        {
          "file": "foto-os-1554-2.jpg",
          "role": "complemento",
          "sizeBytes": 81,
          "sha256": "8ae4fe1ae5f0914bddd4d13c2d3625e39f2896fd78bbded7270bad38afb6e1eb",
          "contentType": "image/jpeg"
        },
        {
          "file": "foto-os-1554-3.jpg",
          "role": "complemento",
          "sizeBytes": 82,
          "sha256": "17fea668fdbfaf7b07b41b9efeb850959ce50e1b3ad30c2275c5e88d54033994",
          "contentType": "image/jpeg"
        }
      ]
    }
  ]
}
```

//! Tipos e validação do contrato da Traça com o manifesto das automações
//! do Cafofo.
//!
//! Contrato permanente: `docs/contrato-manifesto.md` (v1 do contrato da
//! Traça sobre o manifesto v1, padrão da spec-18 do tatupeba#49). Este
//! módulo é o domínio puro do contrato: recebe o texto do manifesto (ou do
//! recibo) e devolve o valor tipado ou a lista de erros nomeados — sem I/O,
//! sem tocar em arquivo nenhum (GOST-27).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

/// O arquivo `manifest.json` não é JSON válido.
pub const ERR_JSON_INVALIDO: &str = "ERR_MANIFEST_JSON_INVALIDO";
/// Versão do padrão de manifesto que a Traça não implementa.
pub const ERR_VERSAO_NAO_SUPORTADA: &str = "ERR_MANIFEST_VERSAO_NAO_SUPORTADA";
/// Campo fora do contrato, no envelope, no item ou no arquivo.
pub const ERR_CAMPO_DESCONHECIDO: &str = "ERR_MANIFEST_CAMPO_DESCONHECIDO";
/// Campo obrigatório ausente ou vazio.
pub const ERR_CAMPO_AUSENTE: &str = "ERR_MANIFEST_CAMPO_AUSENTE";
/// `submissionId` não é um UUID.
pub const ERR_SUBMISSION_ID_INVALIDO: &str = "ERR_MANIFEST_SUBMISSION_ID_INVALIDO";
/// Lista de itens vazia.
pub const ERR_SEM_ITENS: &str = "ERR_MANIFEST_SEM_ITENS";
/// Dois itens com o mesmo `id` no pacote.
pub const ERR_ITEM_ID_DUPLICADO: &str = "ERR_MANIFEST_ITEM_ID_DUPLICADO";
/// Item sem exatamente 1 arquivo `principal`.
pub const ERR_ITEM_SEM_PRINCIPAL: &str = "ERR_MANIFEST_ITEM_SEM_PRINCIPAL";
/// Item sem nenhum arquivo declarado.
pub const ERR_ITEM_SEM_ARQUIVOS: &str = "ERR_TRACA_ITEM_SEM_ARQUIVOS";
/// Papel de arquivo fora de `principal`/`complemento`.
pub const ERR_PAPEL_DESCONHECIDO: &str = "ERR_TRACA_ARQUIVO_PAPEL_DESCONHECIDO";
/// SHA-256 declarado malformado (não é hexadecimal minúsculo de 64).
pub const ERR_HASH_MALFORMADO: &str = "ERR_TRACA_HASH_MALFORMADO";

/// Erro nomeado do contrato: código, campo violado, item (quando for de
/// item) e mensagem legível — o objeto de erro da spec-18.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErroContrato {
    pub code: String,
    pub field: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    pub message: String,
}

impl ErroContrato {
    fn novo(code: &str, field: &str, item: Option<&str>, message: impl Into<String>) -> Self {
        ErroContrato {
            code: code.to_string(),
            field: field.to_string(),
            item: item.map(str::to_string),
            message: message.into(),
        }
    }
}

/// Quem produziu o manifesto (envelope) ou quem processou o pacote
/// (recibo): `{ "name", "version" }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Produtor {
    pub name: String,
    pub version: String,
}

/// Papel de um arquivo dentro do item-documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PapelArquivo {
    /// A captura de referência do documento (exatamente 1 por item).
    Principal,
    /// Ângulo/repetição da mesma captura.
    Complemento,
}

/// Um arquivo declarado de um item: nome exato no pacote, papel, tamanho
/// e SHA-256.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArquivoItem {
    pub file: String,
    pub role: PapelArquivo,
    pub size_bytes: u64,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

/// Um documento lógico a ler: as capturas dele são os arquivos do item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemDocumento {
    pub id: String,
    pub files: Vec<ArquivoItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// O envelope de entrada: `manifest.json` do pacote, no padrão da spec-18.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifesto {
    pub manifest_version: String,
    pub submission_id: String,
    pub submitted_by: String,
    pub converter: Produtor,
    pub submitted_at: String,
    pub items: Vec<ItemDocumento>,
}

const CAMPOS_ENVELOPE: &[&str] = &[
    "manifestVersion",
    "submissionId",
    "submittedBy",
    "converter",
    "submittedAt",
    "items",
];
const CAMPOS_PRODUTOR: &[&str] = &["name", "version"];
const CAMPOS_ITEM: &[&str] = &["id", "files", "expectedType", "language", "note"];
const CAMPOS_ARQUIVO: &[&str] = &["file", "role", "sizeBytes", "sha256", "contentType"];

impl Manifesto {
    /// Lê e valida o texto de um `manifest.json`. Pacote inválido devolve a
    /// lista de erros nomeados — nada é lido parcialmente (fail-fast).
    pub fn parse(fonte: &str) -> Result<Manifesto, Vec<ErroContrato>> {
        let valor: Value = serde_json::from_str(fonte).map_err(|_| {
            vec![ErroContrato::novo(
                ERR_JSON_INVALIDO,
                "manifest.json",
                None,
                "manifest.json não é JSON válido",
            )]
        })?;

        let mut erros = Vec::new();
        verificar_campos_do_manifesto(&valor, &mut erros);
        if !erros.is_empty() {
            return Err(erros);
        }

        let manifesto: Manifesto =
            serde_json::from_value(valor).map_err(|e| vec![classificar_erro_serde(&e)])?;

        let erros = validar_manifesto(&manifesto);
        if erros.is_empty() {
            Ok(manifesto)
        } else {
            Err(erros)
        }
    }

    /// Serializa o manifesto de volta pra JSON (ida e volta do contrato).
    pub fn serializar(&self) -> String {
        serde_json::to_string_pretty(self).expect("manifesto tipado sempre serializa")
    }
}

/// Varredura estrutural sobre o JSON cru: campos desconhecidos (com o item
/// atribuído quando é de item) e papéis de arquivo desconhecidos — os dois
/// casos em que o erro tipado do serde perderia a atribuição exata.
fn verificar_campos_do_manifesto(valor: &Value, erros: &mut Vec<ErroContrato>) {
    let Some(envelope) = valor.as_object() else {
        return;
    };
    for campo in envelope.keys() {
        if !CAMPOS_ENVELOPE.contains(&campo.as_str()) {
            erros.push(ErroContrato::novo(
                ERR_CAMPO_DESCONHECIDO,
                campo,
                None,
                format!("campo fora do contrato: {campo}"),
            ));
        }
    }
    if let Some(converter) = envelope.get("converter").and_then(Value::as_object) {
        for campo in converter.keys() {
            if !CAMPOS_PRODUTOR.contains(&campo.as_str()) {
                erros.push(ErroContrato::novo(
                    ERR_CAMPO_DESCONHECIDO,
                    campo,
                    None,
                    format!("campo fora do contrato em converter: {campo}"),
                ));
            }
        }
    }
    let Some(itens) = envelope.get("items").and_then(Value::as_array) else {
        return;
    };
    for item in itens {
        let Some(objeto) = item.as_object() else {
            continue;
        };
        let id = objeto.get("id").and_then(Value::as_str);
        for campo in objeto.keys() {
            if !CAMPOS_ITEM.contains(&campo.as_str()) {
                erros.push(ErroContrato::novo(
                    ERR_CAMPO_DESCONHECIDO,
                    campo,
                    id,
                    format!("campo fora do contrato no item: {campo}"),
                ));
            }
        }
        let Some(arquivos) = objeto.get("files").and_then(Value::as_array) else {
            continue;
        };
        for arquivo in arquivos {
            let Some(arquivo) = arquivo.as_object() else {
                continue;
            };
            for campo in arquivo.keys() {
                if !CAMPOS_ARQUIVO.contains(&campo.as_str()) {
                    erros.push(ErroContrato::novo(
                        ERR_CAMPO_DESCONHECIDO,
                        campo,
                        id,
                        format!("campo fora do contrato no arquivo: {campo}"),
                    ));
                }
            }
            if let Some(papel) = arquivo.get("role").and_then(Value::as_str)
                && papel != "principal"
                && papel != "complemento"
            {
                erros.push(ErroContrato::novo(
                    ERR_PAPEL_DESCONHECIDO,
                    "items[].files[].role",
                    id,
                    format!("papel de arquivo desconhecido: {papel}"),
                ));
            }
        }
    }
}

/// Traduz o erro do serde tipado pro erro nomeado do contrato.
fn classificar_erro_serde(erro: &serde_json::Error) -> ErroContrato {
    let mensagem = erro.to_string();
    if let Some(campo) = extrair_entre_crases(&mensagem, "missing field ") {
        return ErroContrato::novo(
            ERR_CAMPO_AUSENTE,
            &campo,
            None,
            format!("campo obrigatório ausente: {campo}"),
        );
    }
    ErroContrato::novo(
        ERR_JSON_INVALIDO,
        "manifest.json",
        None,
        format!("estrutura inválida: {mensagem}"),
    )
}

fn extrair_entre_crases(mensagem: &str, prefixo: &str) -> Option<String> {
    let resto = mensagem.strip_prefix(prefixo)?;
    let resto = resto.strip_prefix('`')?;
    let fim = resto.find('`')?;
    Some(resto[..fim].to_string())
}

fn validar_manifesto(manifesto: &Manifesto) -> Vec<ErroContrato> {
    let mut erros = Vec::new();
    if manifesto.manifest_version != "1" {
        erros.push(ErroContrato::novo(
            ERR_VERSAO_NAO_SUPORTADA,
            "manifestVersion",
            None,
            format!(
                "versão do padrão não suportada: {}",
                manifesto.manifest_version
            ),
        ));
    }
    if !uuid_valido(&manifesto.submission_id) {
        erros.push(ErroContrato::novo(
            ERR_SUBMISSION_ID_INVALIDO,
            "submissionId",
            None,
            "submissionId não é um UUID",
        ));
    }
    if manifesto.submitted_by.trim().is_empty() {
        erros.push(ErroContrato::novo(
            ERR_CAMPO_AUSENTE,
            "submittedBy",
            None,
            "campo obrigatório vazio: submittedBy",
        ));
    }
    if manifesto.converter.name.trim().is_empty() {
        erros.push(ErroContrato::novo(
            ERR_CAMPO_AUSENTE,
            "converter.name",
            None,
            "campo obrigatório vazio: converter.name",
        ));
    }
    if manifesto.converter.version.trim().is_empty() {
        erros.push(ErroContrato::novo(
            ERR_CAMPO_AUSENTE,
            "converter.version",
            None,
            "campo obrigatório vazio: converter.version",
        ));
    }
    if manifesto.items.is_empty() {
        erros.push(ErroContrato::novo(
            ERR_SEM_ITENS,
            "items",
            None,
            "pacote sem nenhum item",
        ));
    }
    let mut ids_vistos: HashSet<&str> = HashSet::new();
    for item in &manifesto.items {
        if !ids_vistos.insert(item.id.as_str()) {
            erros.push(ErroContrato::novo(
                ERR_ITEM_ID_DUPLICADO,
                "items[].id",
                Some(&item.id),
                format!("dois itens com o mesmo id no pacote: {}", item.id),
            ));
        }
    }
    for item in &manifesto.items {
        let id = Some(item.id.as_str());
        if item.id.trim().is_empty() {
            erros.push(ErroContrato::novo(
                ERR_CAMPO_AUSENTE,
                "items[].id",
                id,
                "campo obrigatório vazio: items[].id",
            ));
        }
        if item.files.is_empty() {
            erros.push(ErroContrato::novo(
                ERR_ITEM_SEM_ARQUIVOS,
                "items[].files",
                id,
                "item sem nenhum arquivo declarado",
            ));
            continue;
        }
        let principais = item
            .files
            .iter()
            .filter(|f| f.role == PapelArquivo::Principal)
            .count();
        if principais != 1 {
            erros.push(ErroContrato::novo(
                ERR_ITEM_SEM_PRINCIPAL,
                "items[].files",
                id,
                format!("item com {principais} arquivos principal; o contrato exige exatamente 1"),
            ));
        }
        for arquivo in &item.files {
            if arquivo.file.trim().is_empty() {
                erros.push(ErroContrato::novo(
                    ERR_CAMPO_AUSENTE,
                    "items[].files[].file",
                    id,
                    "campo obrigatório vazio: items[].files[].file",
                ));
            }
            if !sha256_valido(&arquivo.sha256) {
                erros.push(ErroContrato::novo(
                    ERR_HASH_MALFORMADO,
                    "items[].files[].sha256",
                    id,
                    "sha256 não é hexadecimal minúsculo de 64 caracteres",
                ));
            }
        }
    }
    erros
}

fn uuid_valido(valor: &str) -> bool {
    let bytes = valor.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => *c == b'-',
            _ => c.is_ascii_hexdigit(),
        })
}

fn sha256_valido(valor: &str) -> bool {
    valor.len() == 64
        && valor
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// Status do pacote no recibo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusRecibo {
    /// Tudo lido, sem revisão pendente.
    Aceito,
    /// Lido, com itens aguardando revisão.
    Revisao,
    /// Validação falhou: nada lido.
    Recusado,
    /// Falha no meio: itens já lidos constam, o pacote volta pra fila.
    Parcial,
}

/// Status de um item no recibo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusItem {
    /// Leitura completa, sem revisão.
    Lido,
    /// Lido, aguardando revisão nomeada.
    Revisao,
    /// Não lido.
    Recusado,
}

/// Uma entrada da revisão nomeada (D7): o campo/linha apontado, o motivo
/// em código nomeado, o trecho que o OCR leu e a confiança quando houver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemRevisao {
    pub field: String,
    pub reason: String,
    pub excerpt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
}

/// O desfecho de um item no recibo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemRecibo {
    pub id: String,
    pub status: StatusItem,
    pub sidecars: Vec<String>,
    pub review: Vec<ItemRevisao>,
    pub errors: Vec<ErroContrato>,
}

/// O recibo que a Traça devolve por pacote (gravado como `recibo.json`
/// na pasta do pacote pelo Cafofo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Recibo {
    pub submission_id: String,
    pub consumer: Produtor,
    pub processed_at: String,
    pub status: StatusRecibo,
    pub items: Vec<ItemRecibo>,
    pub errors: Vec<ErroContrato>,
}

const CAMPOS_RECIBO: &[&str] = &[
    "submissionId",
    "consumer",
    "processedAt",
    "status",
    "items",
    "errors",
];
const CAMPOS_ITEM_RECIBO: &[&str] = &["id", "status", "sidecars", "review", "errors"];
const CAMPOS_REVISAO: &[&str] = &["field", "reason", "excerpt", "confidence"];
const CAMPOS_ERRO: &[&str] = &["code", "field", "item", "message"];

impl Recibo {
    /// Lê e valida estruturalmente o texto de um `recibo.json`.
    pub fn parse(fonte: &str) -> Result<Recibo, Vec<ErroContrato>> {
        let valor: Value = serde_json::from_str(fonte).map_err(|_| {
            vec![ErroContrato::novo(
                ERR_JSON_INVALIDO,
                "recibo.json",
                None,
                "recibo.json não é JSON válido",
            )]
        })?;

        let mut erros = Vec::new();
        verificar_campos_do_recibo(&valor, &mut erros);
        if !erros.is_empty() {
            return Err(erros);
        }

        serde_json::from_value(valor).map_err(|e| vec![classificar_erro_serde(&e)])
    }

    /// Serializa o recibo de volta pra JSON (ida e volta do contrato).
    pub fn serializar(&self) -> String {
        serde_json::to_string_pretty(self).expect("recibo tipado sempre serializa")
    }
}

fn verificar_campos_do_recibo(valor: &Value, erros: &mut Vec<ErroContrato>) {
    let Some(recibo) = valor.as_object() else {
        return;
    };
    for campo in recibo.keys() {
        if !CAMPOS_RECIBO.contains(&campo.as_str()) {
            erros.push(ErroContrato::novo(
                ERR_CAMPO_DESCONHECIDO,
                campo,
                None,
                format!("campo fora do contrato no recibo: {campo}"),
            ));
        }
    }
    if let Some(consumer) = recibo.get("consumer").and_then(Value::as_object) {
        for campo in consumer.keys() {
            if !CAMPOS_PRODUTOR.contains(&campo.as_str()) {
                erros.push(ErroContrato::novo(
                    ERR_CAMPO_DESCONHECIDO,
                    campo,
                    None,
                    format!("campo fora do contrato em consumer: {campo}"),
                ));
            }
        }
    }
    let Some(itens) = recibo.get("items").and_then(Value::as_array) else {
        return;
    };
    for item in itens {
        let Some(objeto) = item.as_object() else {
            continue;
        };
        let id = objeto.get("id").and_then(Value::as_str);
        for campo in objeto.keys() {
            if !CAMPOS_ITEM_RECIBO.contains(&campo.as_str()) {
                erros.push(ErroContrato::novo(
                    ERR_CAMPO_DESCONHECIDO,
                    campo,
                    id,
                    format!("campo fora do contrato no item do recibo: {campo}"),
                ));
            }
        }
        if let Some(revisoes) = objeto.get("review").and_then(Value::as_array) {
            for revisao in revisoes {
                if let Some(revisao) = revisao.as_object() {
                    for campo in revisao.keys() {
                        if !CAMPOS_REVISAO.contains(&campo.as_str()) {
                            erros.push(ErroContrato::novo(
                                ERR_CAMPO_DESCONHECIDO,
                                campo,
                                id,
                                format!("campo fora do contrato na revisão: {campo}"),
                            ));
                        }
                    }
                }
            }
        }
        if let Some(erros_item) = objeto.get("errors").and_then(Value::as_array) {
            verificar_campos_de_erros(erros_item, id, erros);
        }
    }
    if let Some(erros_pacote) = recibo.get("errors").and_then(Value::as_array) {
        verificar_campos_de_erros(erros_pacote, None, erros);
    }
}

fn verificar_campos_de_erros(lista: &[Value], item: Option<&str>, erros: &mut Vec<ErroContrato>) {
    for erro in lista {
        if let Some(erro) = erro.as_object() {
            for campo in erro.keys() {
                if !CAMPOS_ERRO.contains(&campo.as_str()) {
                    erros.push(ErroContrato::novo(
                        ERR_CAMPO_DESCONHECIDO,
                        campo,
                        item,
                        format!("campo fora do contrato no erro: {campo}"),
                    ));
                }
            }
        }
    }
}

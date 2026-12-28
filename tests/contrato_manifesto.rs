//! Teste de contrato da Traça com o manifesto das automações do Cafofo.
//!
//! Contrato permanente: `docs/contrato-manifesto.md`. O pacote de exemplo
//! (OS 1554 do spike, 3 fotos do mesmo documento) vive em
//! `tests/fixtures/pacote-exemplo/`, com `sizeBytes`/`sha256` reais dos
//! arquivos da fixture.

use traca::contrato::{ErroContrato, Manifesto, PapelArquivo, Recibo, StatusItem, StatusRecibo};

fn fixture(nome: &str) -> String {
    let caminho = format!(
        "{}/tests/fixtures/pacote-exemplo/{}",
        env!("CARGO_MANIFEST_DIR"),
        nome
    );
    std::fs::read_to_string(&caminho).unwrap_or_else(|e| panic!("fixture {caminho}: {e}"))
}

fn manifesto_exemplo() -> String {
    fixture("manifest.json")
}

/// Remove a formatação (espaços fora das strings) do JSON, pra os testes
/// não dependerem de como a fixture está formatada em disco.
fn compactar(json: &str) -> String {
    let mut saida = String::with_capacity(json.len());
    let mut dentro_de_string = false;
    let mut escapado = false;
    for c in json.chars() {
        if dentro_de_string {
            saida.push(c);
            if escapado {
                escapado = false;
            } else if c == '\\' {
                escapado = true;
            } else if c == '"' {
                dentro_de_string = false;
            }
        } else if c == '"' {
            dentro_de_string = true;
            saida.push(c);
        } else if !c.is_whitespace() {
            saida.push(c);
        }
    }
    saida
}

/// Troca um trecho do JSON do exemplo (na forma compacta); falha o teste
/// se o trecho não existir (fixture mudou sem o teste acompanhar).
fn mutar(json: &str, de: &str, para: &str) -> String {
    let json = compactar(json);
    assert!(json.contains(de), "trecho não encontrado na fixture: {de}");
    json.replacen(de, para, 1)
}

fn codigos(erros: &[ErroContrato]) -> Vec<&str> {
    erros.iter().map(|e| e.code.as_str()).collect()
}

#[test]
fn pacote_de_exemplo_e_valido() {
    let manifesto = Manifesto::parse(&manifesto_exemplo())
        .unwrap_or_else(|erros| panic!("pacote de exemplo devia ser válido: {erros:?}"));

    assert_eq!(manifesto.manifest_version, "1");
    assert_eq!(
        manifesto.submission_id,
        "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554aa"
    );
    assert_eq!(manifesto.submitted_by, "blau");
    assert_eq!(manifesto.converter.name, "cafofo-automacoes");
    assert_eq!(manifesto.items.len(), 1);

    let item = &manifesto.items[0];
    assert_eq!(item.id, "os-1554");
    assert_eq!(item.expected_type.as_deref(), Some("ordem-de-servico"));
    assert_eq!(item.language.as_deref(), Some("pt-BR"));
    assert_eq!(item.files.len(), 3);
    let principais: Vec<_> = item
        .files
        .iter()
        .filter(|f| f.role == PapelArquivo::Principal)
        .collect();
    assert_eq!(principais.len(), 1);
    assert_eq!(principais[0].file, "foto-os-1554-1.jpg");
    assert_eq!(principais[0].size_bytes, 80);
    assert_eq!(
        principais[0].sha256,
        "63ef8c4c907eaae4f07e6545c6a9d4c1247c2b0a411f44d7ef853f5bbb660538"
    );

    // Ida e volta: serializar e reparsear preserva o manifesto.
    let serializado = manifesto.serializar();
    let reparseado = Manifesto::parse(&serializado).expect("serializado deve reparsear");
    assert_eq!(reparseado, manifesto);
}

#[test]
fn recibo_de_exemplo_e_valido() {
    let recibo = Recibo::parse(&fixture("recibo.json"))
        .unwrap_or_else(|erros| panic!("recibo de exemplo devia ser válido: {erros:?}"));

    assert_eq!(recibo.submission_id, "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554aa");
    assert_eq!(recibo.consumer.name, "traca");
    assert_eq!(recibo.status, StatusRecibo::Revisao);
    assert_eq!(recibo.items.len(), 1);

    let item = &recibo.items[0];
    assert_eq!(item.id, "os-1554");
    assert_eq!(item.status, StatusItem::Revisao);
    assert_eq!(
        item.sidecars,
        [
            "foto-os-1554-1.json",
            "foto-os-1554-1.md",
            "foto-os-1554-1-texto.pdf"
        ]
    );
    assert_eq!(item.review.len(), 1);
    let revisao = &item.review[0];
    assert_eq!(revisao.field, "items[0].campos.cnpjEmissor");
    assert_eq!(revisao.reason, "DIGITO_VERIFICADOR_INVALIDO");
    assert_eq!(revisao.excerpt, "07.401.001/0001-00");
    assert_eq!(revisao.confidence, Some(0.87));

    let serializado = recibo.serializar();
    let reparseado = Recibo::parse(&serializado).expect("serializado deve reparsear");
    assert_eq!(reparseado, recibo);
}

#[test]
fn json_invalido_e_recusado_com_codigo_nomeado() {
    let erros = Manifesto::parse("{ isto nao e json").unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_JSON_INVALIDO"]);
    assert_eq!(erros[0].field, "manifest.json");
}

#[test]
fn versao_nao_suportada_e_recusada() {
    let json = mutar(
        &manifesto_exemplo(),
        "\"manifestVersion\":\"1\"",
        "\"manifestVersion\":\"2\"",
    );
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_VERSAO_NAO_SUPORTADA"]);
    assert_eq!(erros[0].field, "manifestVersion");
}

#[test]
fn campo_desconhecido_no_envelope_e_recusado() {
    let json = mutar(
        &manifesto_exemplo(),
        "\"submittedBy\":\"blau\"",
        "\"submittedBy\":\"blau\",\"surpresa\":1",
    );
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_CAMPO_DESCONHECIDO"]);
    assert_eq!(erros[0].field, "surpresa");
}

#[test]
fn campo_desconhecido_no_item_e_recusado() {
    let json = mutar(
        &manifesto_exemplo(),
        "\"expectedType\":\"ordem-de-servico\"",
        "\"expectedType\":\"ordem-de-servico\",\"cor\":\"vermelho\"",
    );
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_CAMPO_DESCONHECIDO"]);
    assert_eq!(erros[0].field, "cor");
    assert_eq!(erros[0].item.as_deref(), Some("os-1554"));
}

#[test]
fn campo_obrigatorio_ausente_e_recusado() {
    let json = mutar(&manifesto_exemplo(), ",\"submittedBy\":\"blau\"", "");
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_CAMPO_AUSENTE"]);
    assert_eq!(erros[0].field, "submittedBy");
}

#[test]
fn submission_id_invalido_e_recusado() {
    let json = mutar(
        &manifesto_exemplo(),
        "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554aa",
        "nao-e-um-uuid",
    );
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_SUBMISSION_ID_INVALIDO"]);
    assert_eq!(erros[0].field, "submissionId");
}

#[test]
fn pacote_sem_itens_e_recusado() {
    let json = r#"{
        "manifestVersion": "1",
        "submissionId": "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554aa",
        "submittedBy": "blau",
        "converter": { "name": "cafofo-automacoes", "version": "1.0.0" },
        "submittedAt": "2026-12-27T20:15:00-03:00",
        "items": []
    }"#;
    let erros = Manifesto::parse(json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_SEM_ITENS"]);
}

#[test]
fn item_id_duplicado_e_recusado() {
    let json = r#"{
        "manifestVersion": "1",
        "submissionId": "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554aa",
        "submittedBy": "blau",
        "converter": { "name": "cafofo-automacoes", "version": "1.0.0" },
        "submittedAt": "2026-12-27T20:15:00-03:00",
        "items": [
            { "id": "doc", "files": [ { "file": "a.jpg", "role": "principal", "sizeBytes": 1, "sha256": "63ef8c4c907eaae4f07e6545c6a9d4c1247c2b0a411f44d7ef853f5bbb660538" } ] },
            { "id": "doc", "files": [ { "file": "b.jpg", "role": "principal", "sizeBytes": 1, "sha256": "63ef8c4c907eaae4f07e6545c6a9d4c1247c2b0a411f44d7ef853f5bbb660538" } ] }
        ]
    }"#;
    let erros = Manifesto::parse(json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_ITEM_ID_DUPLICADO"]);
    assert_eq!(erros[0].item.as_deref(), Some("doc"));
}

#[test]
fn item_sem_arquivos_e_recusado() {
    let json = r#"{
        "manifestVersion": "1",
        "submissionId": "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554aa",
        "submittedBy": "blau",
        "converter": { "name": "cafofo-automacoes", "version": "1.0.0" },
        "submittedAt": "2026-12-27T20:15:00-03:00",
        "items": [ { "id": "os-1554", "files": [] } ]
    }"#;
    let erros = Manifesto::parse(json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_TRACA_ITEM_SEM_ARQUIVOS"]);
    assert_eq!(erros[0].item.as_deref(), Some("os-1554"));
}

#[test]
fn item_com_dois_principais_e_recusado() {
    let json = mutar(
        &manifesto_exemplo(),
        "\"file\":\"foto-os-1554-2.jpg\",\"role\":\"complemento\"",
        "\"file\":\"foto-os-1554-2.jpg\",\"role\":\"principal\"",
    );
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_ITEM_SEM_PRINCIPAL"]);
    assert_eq!(erros[0].item.as_deref(), Some("os-1554"));
}

#[test]
fn papel_desconhecido_e_recusado() {
    let json = mutar(
        &manifesto_exemplo(),
        "\"role\":\"principal\"",
        "\"role\":\"capa\"",
    );
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_TRACA_ARQUIVO_PAPEL_DESCONHECIDO"]);
    assert_eq!(erros[0].item.as_deref(), Some("os-1554"));
}

#[test]
fn hash_malformado_e_recusado() {
    let json = mutar(
        &manifesto_exemplo(),
        "63ef8c4c907eaae4f07e6545c6a9d4c1247c2b0a411f44d7ef853f5bbb660538",
        "63ef8c4c",
    );
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_TRACA_HASH_MALFORMADO"]);
    assert_eq!(erros[0].item.as_deref(), Some("os-1554"));
}

#[test]
fn submission_id_com_tamanho_certo_mas_invalido_e_recusado() {
    // 36 caracteres com as posições de hífen certas, mas "zz" no fim não é
    // hexadecimal: tamanho certo não basta, o conteúdo tem de conferir.
    let json = mutar(
        &manifesto_exemplo(),
        "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554aa",
        "7b3f1c2e-9a44-4e5b-b8c1-2d6f0a1554zz",
    );
    let erros = Manifesto::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_SUBMISSION_ID_INVALIDO"]);
    assert_eq!(erros[0].field, "submissionId");
}

#[test]
fn recibo_com_campo_desconhecido_em_erro_e_recusado() {
    let json = mutar(
        &fixture("recibo.json"),
        "\"errors\":[],\"id\":\"os-1554\"",
        "\"errors\":[{\"code\":\"ERR_X\",\"field\":\"f\",\"message\":\"m\",\"surpresa\":1}],\"id\":\"os-1554\"",
    );
    let erros = Recibo::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_CAMPO_DESCONHECIDO"]);
    assert_eq!(erros[0].field, "surpresa");
    assert_eq!(erros[0].item.as_deref(), Some("os-1554"));
}

#[test]
fn recibo_com_campo_desconhecido_e_recusado() {
    let json = mutar(
        &fixture("recibo.json"),
        "\"consumer\":",
        "\"surpresa\":1,\"consumer\":",
    );
    let erros = Recibo::parse(&json).unwrap_err();
    assert_eq!(codigos(&erros), ["ERR_MANIFEST_CAMPO_DESCONHECIDO"]);
    assert_eq!(erros[0].field, "surpresa");
}

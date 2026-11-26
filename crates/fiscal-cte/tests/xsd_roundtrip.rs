//! End-to-end gate: build a CT-e Normal, sign it, and validate the signed
//! document against the **official CT-e 4.00 XSD** (via `fiscal-xsd`).
//!
//! This is the real proof that the `builder.rs` block ordering matches the
//! schema — a misplaced element fails XSD validation here, before any
//! transmission. The certificate CNPJ need not match `emit/CNPJ`: XSD checks
//! structure only, not business rules.

mod common;

use fiscal_crypto::certificate::load_certificate;
use fiscal_cte::{build_cte_xml, sign_cte_xml};

fn test_pfx() -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../..",
        "/tests/fixtures/certs/novo_cert_cnpj_06157250000116_senha_minhasenha.pfx"
    );
    std::fs::read(path).expect("test PFX not found")
}

fn gate(data: &fiscal_cte::CteBuildData, ctx: &str) {
    let xml = build_cte_xml(data).unwrap();
    let cert = load_certificate(&test_pfx(), "minhasenha").expect("load cert");
    let signed = sign_cte_xml(&xml, &cert.private_key, &cert.certificate).expect("sign");
    if let Err(errs) = fiscal_xsd::schemas::cte().validate(&signed) {
        panic!("{ctx} falhou no XSD oficial 4.00:\n{}", errs.join("\n"));
    }
}

#[test]
fn signed_cte_validates_against_official_xsd() {
    gate(&common::sample_cte(), "CT-e Normal");
}

#[test]
fn cte_complementar_validates() {
    // tpCTe 1: emite infCteComp{chCTe} no lugar de infCTeNorm.
    let mut d = common::sample_cte();
    d.ide.tp_cte = "1".into();
    d.inf_cte_comp = vec!["3".repeat(44)];
    gate(&d, "CT-e Complementar");
}

#[test]
fn cte_substituto_validates() {
    // tpCTe 3: infCTeNorm com infCteSub{chCte, indAlteraToma}.
    let mut d = common::sample_cte();
    d.ide.tp_cte = "3".into();
    d.inf_cte_norm.inf_cte_sub = Some(fiscal_cte::types::InfCteSub {
        ch_cte: "3".repeat(44),
        ind_altera_toma: Some("1".into()),
    });
    gate(&d, "CT-e Substituto");
}

#[test]
fn v_tot_dfe_e_o_ultimo_filho_de_imp() {
    // NT 2025.001: SVRS compara vRec com vTotDFe e rejeita 531 quando ausente.
    let xml = build_cte_xml(&common::sample_cte()).unwrap();
    assert!(
        xml.contains("<vTotDFe>1500.00</vTotDFe></imp>"),
        "vTotDFe deve fechar o grupo imp: {xml}"
    );
}

#[test]
fn cte_com_ibs_cbs_validates() {
    use fiscal_cte::types::{GIbsCbsCte, IbsCbsCte};
    let mut d = common::sample_cte();
    let imp = &mut d.imp;
    imp.ibs_cbs = Some(IbsCbsCte {
        cst: "000".into(),
        c_class_trib: "000001".into(),
        ind_doacao: false,
        g_ibs_cbs: Some(GIbsCbsCte {
            v_bc: "1500.00".into(),
            p_ibs_uf: "0.1000".into(),
            v_ibs_uf: "1.50".into(),
            p_ibs_mun: "0.0000".into(),
            v_ibs_mun: "0.00".into(),
            v_ibs: "1.50".into(),
            p_cbs: "0.9000".into(),
            v_cbs: "13.50".into(),
        }),
        g_trib_sn: None,
        g_estorno_cred: None,
    });
    imp.v_tot_dfe = Some("1515.00".into());
    gate(&d, "CT-e com IBS/CBS");
}

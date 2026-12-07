//! Gate: build an NFS-e DPS, sign it, validate against the official DPS_v1.01
//! XSD via fiscal-xsd.
use fiscal_crypto::certificate::load_certificate;
use fiscal_cte::types::Documento;
use fiscal_cte::types_nfse::*;
use fiscal_cte::{build_dps_xml, build_dps_xml_with, sign_dps_xml};

fn test_pfx() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../..",
        "/tests/fixtures/certs/novo_cert_cnpj_06157250000116_senha_minhasenha.pfx"
    ))
    .expect("pfx")
}

fn sample() -> DpsBuildData {
    DpsBuildData {
        ide: IdeDps {
            tp_amb: "2".into(),
            dh_emi: "2026-06-06T10:00:00-03:00".parse().unwrap(),
            ver_aplic: "dfehub-1.0".into(),
            serie: "1".into(),
            n_dps: 1,
            d_compet: "2026-06-06".into(),
            tp_emit: "1".into(),
            c_loc_emi: "3550308".into(),
        },
        prest: Prestador {
            doc: Documento::Cnpj("12345678000190".into()),
            im: Some("123456".into()),
            x_nome: "PRESTADOR TESTE LTDA".into(),
            end: Some(EnderNac {
                x_lgr: "RUA A".into(),
                nro: "10".into(),
                x_cpl: None,
                x_bairro: "CENTRO".into(),
                c_mun: "3550308".into(),
                cep: "01001000".into(),
            }),
            fone: None,
            email: None,
            reg_trib: RegTrib {
                op_simp_nac: "3".into(),
                reg_ap_trib_sn: Some("1".into()),
                reg_esp_trib: "0".into(),
            },
        },
        toma: Some(Pessoa {
            doc: Documento::Cpf("34493536837".into()),
            im: None,
            x_nome: "FULANO DE TAL".into(),
            end: None,
            fone: None,
            email: None,
        }),
        serv: Servico {
            c_loc_prestacao: "3550308".into(),
            c_trib_nac: "010101".into(),
            c_trib_mun: None,
            x_desc_serv: "SERVICO DE TESTE".into(),
            c_nbs: Some("115021000".into()),
        },
        valores: Valores {
            v_serv: "100.00".into(),
            trib: Trib {
                trib_mun: TribMun {
                    trib_issqn: "1".into(),
                    p_aliq: Some("5.00".into()),
                    tp_ret_issqn: "1".into(),
                },
                trib_fed: None,
                p_tot_trib_sn: Some("6.00".into()),
            },
        },
        ibscbs: None,
    }
}

#[test]
fn signed_dps_validates_against_official_xsd() {
    let xml = build_dps_xml(&sample());
    let cert = load_certificate(&test_pfx(), "minhasenha").expect("cert");
    let signed = sign_dps_xml(&xml, &cert.private_key, &cert.certificate).expect("sign");
    if let Err(errs) = fiscal_xsd::schemas::dps().validate(&signed) {
        panic!("DPS falhou no XSD oficial 1.01:\n{}", errs.join("\n"));
    }
}

#[test]
fn simples_nacional_me_epp_fields_are_emitted() {
    let xml = build_dps_xml(&sample());
    // tpEmit=1: prestador name comes from the CNC (Sefin E0121).
    assert!(!xml.contains("<xNome>PRESTADOR TESTE LTDA</xNome>"));
    assert!(xml.contains(
        "<opSimpNac>3</opSimpNac><regApTribSN>1</regApTribSN><regEspTrib>0</regEspTrib>"
    ));
    assert!(xml.contains("<totTrib><pTotTribSN>6.00</pTotTribSN></totTrib>"));
    assert!(xml.contains("<xDescServ>SERVICO DE TESTE</xDescServ><cNBS>115021000</cNBS>"));
}

/// Payloads without the new optional fields keep the previous output:
/// no regApTribSN, indTotTrib=0, no cNBS.
fn sample_nao_optante() -> DpsBuildData {
    let mut data = sample();
    data.prest.reg_trib.op_simp_nac = "1".into();
    data.prest.reg_trib.reg_ap_trib_sn = None;
    data.serv.c_nbs = None;
    data.valores.trib.p_tot_trib_sn = None;
    data
}

#[test]
fn nao_optante_without_new_fields_keeps_previous_output() {
    let xml = build_dps_xml(&sample_nao_optante());
    assert!(xml.contains("<opSimpNac>1</opSimpNac><regEspTrib>0</regEspTrib>"));
    assert!(!xml.contains("regApTribSN"));
    assert!(xml.contains("<totTrib><indTotTrib>0</indTotTrib></totTrib>"));
    assert!(!xml.contains("cNBS"));
    let cert = load_certificate(&test_pfx(), "minhasenha").expect("cert");
    let signed = sign_dps_xml(&xml, &cert.private_key, &cert.certificate).expect("sign");
    if let Err(errs) = fiscal_xsd::schemas::dps().validate(&signed) {
        panic!(
            "DPS nao optante falhou no XSD oficial 1.01:\n{}",
            errs.join("\n")
        );
    }
}

#[test]
fn prestador_name_is_sent_when_issuer_is_not_the_prestador() {
    let mut data = sample_nao_optante();
    data.ide.tp_emit = "2".into();
    let xml = build_dps_xml(&data);
    assert!(xml.contains("<xNome>PRESTADOR TESTE LTDA</xNome>"));
}

#[test]
fn signed_dps_with_ibscbs_and_tribfed_validates() {
    let mut data = sample();
    data.valores.trib.trib_fed = Some(TribFed {
        piscofins: Some(PisCofins {
            cst: "01".into(),
            v_bc: Some("100.00".into()),
            p_aliq_pis: Some("0.65".into()),
            p_aliq_cofins: Some("3.00".into()),
            v_pis: Some("0.65".into()),
            v_cofins: Some("3.00".into()),
            tp_ret: Some("0".into()),
        }),
        v_ret_cp: None,
        v_ret_irrf: Some("1.50".into()),
        v_ret_csll: Some("1.00".into()),
    });
    data.ibscbs = Some(sample_ibscbs());
    let xml = build_dps_xml(&data);
    let cert = load_certificate(&test_pfx(), "minhasenha").expect("cert");
    let signed = sign_dps_xml(&xml, &cert.private_key, &cert.certificate).expect("sign");
    if let Err(errs) = fiscal_xsd::schemas::dps().validate(&signed) {
        panic!("DPS c/ IBSCBS+tribFed falhou no XSD:\n{}", errs.join("\n"));
    }
}

#[test]
fn signed_nfse_cancelamento_validates() {
    use fiscal_cte::{build_nfse_cancelamento, sign_nfse_evento_xml};
    let xml = build_nfse_cancelamento(
        &"1".repeat(50),
        "12345678000190",
        "1",
        "Erro na emissao",
        "2",
        "2026-06-06T10:00:00-03:00",
    );
    let cert = load_certificate(&test_pfx(), "minhasenha").expect("cert");
    let signed = sign_nfse_evento_xml(&xml, &cert.private_key, &cert.certificate).expect("sign");
    if let Err(errs) = fiscal_xsd::schemas::nfse_evento().validate(&signed) {
        panic!("pedRegEvento falhou no XSD:\n{}", errs.join("\n"));
    }
}

fn sample_ibscbs() -> Ibscbs {
    Ibscbs {
        fin_nfse: "0".into(),
        ind_final: Some("1".into()),
        c_ind_op: Some("100101".into()),
        ind_dest: "0".into(),
        cst: "000".into(),
        c_class_trib: "000001".into(),
        c_cred_pres: None,
        ..Default::default()
    }
}

fn sign(xml: &str) -> String {
    let cert = load_certificate(&test_pfx(), "minhasenha").expect("cert");
    sign_dps_xml(xml, &cert.private_key, &cert.certificate).expect("sign")
}

fn assert_nt009_valid(xml: &str, ctx: &str) {
    if let Err(errs) = fiscal_xsd::schemas::dps_nt009().validate(&sign(xml)) {
        panic!("{ctx} falhou no XSD NT 009:\n{}", errs.join("\n"));
    }
}

/// Sefin E1235 em produção restrita: o leiaute anterior não passa no XSD da
/// NT 009 (cLocEmi sem finNFSe antes).
#[test]
fn nt004_layout_is_rejected_by_nt009_xsd() {
    let errs = fiscal_xsd::schemas::dps_nt009()
        .validate(&sign(&build_dps_xml(&sample())))
        .unwrap_err();
    assert!(errs.join("\n").contains("cLocEmi"), "{errs:?}");
}

#[test]
fn nt009_without_ibscbs_emits_fin_nfse_before_c_loc_emi() {
    let xml = build_dps_xml_with(&sample(), LeiauteDps::Nt009);
    assert!(xml.contains("<tpEmit>1</tpEmit><finNFSe>0</finNFSe><cLocEmi>"));
    assert!(xml.contains("<cNBS>115021000</cNBS><xDescServ>SERVICO DE TESTE</xDescServ>"));
    assert_nt009_valid(&xml, "DPS NT 009 sem IBSCBS");
    assert_nt009_valid(
        &build_dps_xml_with(&sample_nao_optante(), LeiauteDps::Nt009),
        "DPS NT 009 nao optante",
    );
}

#[test]
fn nt009_with_ibscbs_moves_fin_nfse_and_cst_to_trib() {
    let mut data = sample();
    data.ibscbs = Some(sample_ibscbs());
    let xml = build_dps_xml_with(&data, LeiauteDps::Nt009);
    let ibscbs = &xml[xml.find("<IBSCBS>").expect("IBSCBS")..];
    assert!(!ibscbs.contains("finNFSe"));
    assert!(ibscbs.contains("<trib><CST>000</CST><cClassTrib>000001</cClassTrib></trib>"));
    assert!(!ibscbs.contains("gIBSCBS"));
    assert_eq!(xml.matches("<finNFSe>").count(), 1);
    assert_nt009_valid(&xml, "DPS NT 009 c/ IBSCBS");
}

#[test]
fn nt009_cred_pres_goes_in_gibscbs_after_class_trib() {
    let mut data = sample();
    let mut ib = sample_ibscbs();
    ib.c_cred_pres = Some("01".into());
    data.ibscbs = Some(ib);
    let xml = build_dps_xml_with(&data, LeiauteDps::Nt009);
    assert!(xml.contains(
        "<cClassTrib>000001</cClassTrib><gIBSCBS><cCredPres>01</cCredPres></gIBSCBS></trib>"
    ));
    assert_nt009_valid(&xml, "DPS NT 009 c/ cCredPres");
}

#[test]
fn nt004_output_is_unchanged() {
    let mut data = sample();
    data.ibscbs = Some(sample_ibscbs());
    assert_eq!(build_dps_xml(&data), build_dps_xml_with(&data, LeiauteDps::Nt004));
    let xml = build_dps_xml(&data);
    assert!(xml.contains("<tpEmit>1</tpEmit><cLocEmi>"));
    assert!(xml.contains("<IBSCBS><finNFSe>0</finNFSe>"));
    assert!(xml.contains("<trib><gIBSCBS><CST>000</CST>"));
}

fn nt009_with(f: impl FnOnce(&mut Ibscbs)) -> String {
    let mut data = sample();
    let mut ib = sample_ibscbs();
    f(&mut ib);
    data.ibscbs = Some(ib);
    build_dps_xml_with(&data, LeiauteDps::Nt009)
}

#[test]
fn nt009_c_ind_op_is_optional() {
    let xml = nt009_with(|ib| ib.c_ind_op = None);
    assert!(!xml.contains("cIndOp"));
    assert_nt009_valid(&xml, "DPS NT 009 sem cIndOp");
}

#[test]
fn nt009_tp_oper_ente_gov_and_ref_nfse_in_xsd_order() {
    let chave = format!("{}{}", "3550308", "1".repeat(43));
    let xml = nt009_with(|ib| {
        ib.tp_oper = Some("1".into());
        ib.tp_ente_gov = Some("4".into());
        ib.g_ref_nfse = vec![chave.clone(), chave.clone()];
        ib.ind_dest = "1".into();
        ib.dest = Some(DestIbscbs {
            doc: DocDest::Cnpj("44555666000172".into()),
            x_nome: "DESTINATARIO LTDA".into(),
            end: Some(EnderNac {
                x_lgr: "AV PAULISTA".into(),
                nro: "1000".into(),
                x_cpl: None,
                x_bairro: "BELA VISTA".into(),
                c_mun: "3550308".into(),
                cep: "01310100".into(),
            }),
            fone: None,
            email: Some("d@x.com".into()),
        });
    });
    assert!(xml.contains("<cIndOp>100101</cIndOp><tpOper>1</tpOper><gRefNFSe><refNFSe>"));
    assert!(xml.contains("</gRefNFSe><tpEnteGov>4</tpEnteGov><indDest>1</indDest><dest><CNPJ>"));
    assert_nt009_valid(&xml, "DPS NT 009 c/ tpOper+gRefNFSe+tpEnteGov+dest");
}

#[test]
fn nt009_dest_nif_and_c_nao_nif_validate() {
    for doc in [DocDest::Nif("AB123456".into()), DocDest::CNaoNif("1".into()), DocDest::Cpf("12345678909".into())] {
        let xml = nt009_with(|ib| {
            ib.ind_dest = "1".into();
            ib.dest = Some(DestIbscbs { doc, x_nome: "EXTERIOR".into(), end: None, fone: None, email: None });
        });
        assert_nt009_valid(&xml, "DPS NT 009 c/ dest");
    }
}

#[test]
fn nt009_g_trib_regular_and_g_dif_after_cred_pres() {
    let xml = nt009_with(|ib| {
        ib.c_cred_pres = Some("01".into());
        ib.g_trib_regular = Some(TribRegularIbscbs { cst_reg: "000".into(), c_class_trib_reg: "000001".into() });
        ib.g_dif = Some(DifIbscbs { p_dif_uf: "10.00".into(), p_dif_mun: "20.00".into(), p_dif_cbs: "100".into() });
    });
    assert!(xml.contains(
        "<gIBSCBS><cCredPres>01</cCredPres><gTribRegular><CSTReg>000</CSTReg><cClassTribReg>000001</cClassTribReg></gTribRegular><gDif><pDifUF>10.00</pDifUF><pDifMun>20.00</pDifMun><pDifCBS>100</pDifCBS></gDif></gIBSCBS>"
    ));
    assert_nt009_valid(&xml, "DPS NT 009 c/ gTribRegular+gDif");
    // gIBSCBS sem cCredPres
    let xml = nt009_with(|ib| {
        ib.g_dif = Some(DifIbscbs { p_dif_uf: "0".into(), p_dif_mun: "0".into(), p_dif_cbs: "0".into() });
    });
    assert_nt009_valid(&xml, "DPS NT 009 c/ gDif sozinho");
}

#[test]
fn nt009_bens_moveis_validate() {
    let xml = nt009_with(|ib| {
        ib.bens_moveis = vec![BemMovel { c_ncm: "84295100".into(), x_ncm: "CARREGADEIRA".into(), qtd: "2".into() }];
    });
    assert!(xml.contains("<bensMoveis><cNCMBemMovel>84295100</cNCMBemMovel>"));
    assert_nt009_valid(&xml, "DPS NT 009 c/ bensMoveis");
}

#[test]
fn nt004_ignores_nt009_only_ibscbs_fields() {
    let mut data = sample();
    let mut ib = sample_ibscbs();
    ib.tp_oper = Some("1".into());
    ib.g_dif = Some(DifIbscbs { p_dif_uf: "0".into(), p_dif_mun: "0".into(), p_dif_cbs: "0".into() });
    data.ibscbs = Some(ib);
    let xml = build_dps_xml(&data);
    assert!(!xml.contains("tpOper") && !xml.contains("gDif"));
}

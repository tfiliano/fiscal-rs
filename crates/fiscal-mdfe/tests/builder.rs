//! Integration tests: full road-modal MDF-e XML build + access key.

use chrono::{FixedOffset, TimeZone};
use fiscal_core::xml_builder::access_key::calculate_mod11;
use fiscal_mdfe::build_mdfe_xml;
use fiscal_mdfe::types::*;

/// A representative road-modal MDF-e with two linked NF-e, one trailer, one
/// driver, an ANTT block, and additional info. `numeric_code` is fixed so the
/// access key is deterministic.
fn sample() -> MdfeBuildData {
    let tz = FixedOffset::west_opt(3 * 3600).unwrap();
    let dh = tz.with_ymd_and_hms(2026, 6, 4, 9, 30, 0).unwrap();

    MdfeBuildData {
        ide: Ide {
            c_uf: "43".to_string(), // RS
            tp_amb: "2".to_string(),
            tp_emit: "1".to_string(),
            tp_transp: None,
            serie: 1,
            n_mdf: 123,
            modal: "1".to_string(),
            dh_emi: dh,
            tp_emis: "1".to_string(),
            proc_emi: None,
            ver_proc: None,
            uf_ini: "RS".to_string(),
            uf_fim: "SC".to_string(),
            inf_mun_carrega: vec![MunCarrega {
                c_mun: "4314902".to_string(),
                x_mun: "Porto Alegre".to_string(),
            }],
            inf_percurso: vec!["SC".to_string()],
            dh_ini_viagem: Some(dh),
        },
        emit: Emit {
            cnpj: "12345678000190".to_string(),
            ie: Some("1234567890".to_string()),
            x_nome: "Transportadora Exemplo LTDA".to_string(),
            x_fant: Some("Exemplo Log".to_string()),
            ender_emit: EnderEmit {
                x_lgr: "Av. Brasil".to_string(),
                nro: "1000".to_string(),
                x_cpl: None,
                x_bairro: "Centro".to_string(),
                c_mun: "4314902".to_string(),
                x_mun: "Porto Alegre".to_string(),
                cep: "90000000".to_string(),
                uf: "RS".to_string(),
                fone: None,
                email: None,
            },
        },
        modal: Modal::Rodo(Rodo {
            inf_antt: Some(InfAntt {
                rntrc: Some("12345678".to_string()),
                inf_ciot: vec![],
                vale_ped: vec![],
                inf_contratante: vec![],
                inf_pag: vec![],
            }),
            veic_tracao: VeicTracao {
                c_int: None,
                placa: "ABC1D23".to_string(),
                renavam: Some("12345678901".to_string()),
                tara: 8000,
                cap_kg: Some(25000),
                cap_m3: None,
                prop: None,
                condutor: vec![Condutor {
                    x_nome: "João da Silva".to_string(),
                    cpf: "12345678909".to_string(),
                }],
                tp_rod: "06".to_string(),
                tp_car: "02".to_string(),
                uf: Some("RS".to_string()),
            },
            veic_reboque: vec![VeicReboque {
                c_int: None,
                placa: "XYZ4E56".to_string(),
                renavam: Some("98765432109".to_string()),
                tara: 5000,
                cap_kg: Some(30000),
                cap_m3: None,
                prop: None,
                tp_car: "02".to_string(),
                uf: Some("RS".to_string()),
            }],
        }),
        inf_doc: InfDoc {
            inf_mun_descarga: vec![MunDescarga {
                c_mun: "4205407".to_string(),
                x_mun: "Florianopolis".to_string(),
                inf_nfe: vec![
                    "43260312345678000190550010000001231123456780".to_string(),
                    "43260312345678000190550010000001241123456781".to_string(),
                ],
                inf_cte: vec![],
                inf_mdfe: vec![],
            }],
        },
        tot: Tot {
            q_cte: None,
            q_nfe: Some(2),
            q_mdfe: None,
            v_carga: 15000.0,
            c_unid: "01".to_string(),
            q_carga: 1200.5,
        },
        seg: vec![],
        prod_pred: None,
        inf_adic: Some(InfAdic {
            inf_ad_fisco: None,
            inf_cpl: Some("Carga frágil".to_string()),
        }),
        numeric_code: Some("00000001".to_string()),
    }
}

#[test]
fn builds_well_formed_road_mdfe() {
    let xml = build_mdfe_xml(&sample()).unwrap();

    // Envelope + signed root.
    assert!(xml.starts_with("<MDFe xmlns=\"http://www.portalfiscal.inf.br/mdfe\">"));
    assert!(xml.contains("<infMDFe versao=\"3.00\" Id=\"MDFe"));
    assert!(xml.ends_with("</MDFe>"));

    // Blocks present in schema order.
    let pos = |needle: &str| {
        xml.find(needle)
            .unwrap_or_else(|| panic!("missing {needle}"))
    };
    assert!(pos("<ide>") < pos("<emit>"));
    assert!(pos("<emit>") < pos("<infModal"));
    assert!(pos("<infModal") < pos("<infDoc>"));
    assert!(pos("<infDoc>") < pos("<tot>"));
    assert!(pos("<tot>") < pos("<infAdic>"));

    // ide ordering: mod=58 / cMDF / cDV / modal.
    assert!(xml.contains("<mod>58</mod>"));
    assert!(xml.contains("<cMDF>00000001</cMDF>"));
    assert!(xml.contains("<modal>1</modal>"));
    assert!(pos("<cMDF>") < pos("<cDV>"));
    assert!(pos("<cDV>") < pos("<modal>"));

    // Road modal content.
    assert!(xml.contains("<infModal versaoModal=\"3.00\">"));
    assert!(xml.contains("<rodo>"));
    assert!(xml.contains("<RNTRC>12345678</RNTRC>"));
    assert!(xml.contains("<veicTracao>"));
    assert!(xml.contains("<placa>ABC1D23</placa>"));
    assert!(
        xml.contains("<condutor><xNome>João da Silva</xNome><CPF>12345678909</CPF></condutor>")
    );
    assert!(xml.contains("<veicReboque>"));
    assert!(xml.contains("<placa>XYZ4E56</placa>"));

    // Linked docs + totals.
    assert!(xml.contains("<chNFe>43260312345678000190550010000001231123456780</chNFe>"));
    assert!(xml.contains("<chNFe>43260312345678000190550010000001241123456781</chNFe>"));
    assert!(xml.contains("<qNFe>2</qNFe>"));
    assert!(xml.contains("<vCarga>15000.00</vCarga>"));
    assert!(xml.contains("<cUnid>01</cUnid>"));
    assert!(xml.contains("<qCarga>1200.5000</qCarga>"));

    // infAdic.
    assert!(xml.contains("<infCpl>Carga frágil</infCpl>"));
}

#[test]
fn access_key_embedded_in_id_is_valid() {
    let xml = build_mdfe_xml(&sample()).unwrap();

    // Extract the 44-digit key from Id="MDFe{key}".
    let start = xml.find("Id=\"MDFe").unwrap() + "Id=\"MDFe".len();
    let key = &xml[start..start + 44];

    assert_eq!(key.len(), 44);
    assert!(key.bytes().all(|b| b.is_ascii_digit()));

    // Layout checks.
    assert_eq!(&key[0..2], "43"); // cUF
    assert_eq!(&key[2..6], "2606"); // AAMM (2026-06)
    assert_eq!(&key[6..20], "12345678000190"); // CNPJ
    assert_eq!(&key[20..22], "58"); // mod
    assert_eq!(&key[22..25], "001"); // serie
    assert_eq!(&key[25..34], "000000123"); // nMDF
    assert_eq!(&key[34..35], "1"); // tpEmis
    assert_eq!(&key[35..43], "00000001"); // cMDF

    // Check digit is the mod-11 of the first 43 digits.
    let dv = calculate_mod11(&key[..43]);
    assert_eq!(key.as_bytes()[43] - b'0', dv);
}

#[test]
fn aereo_modal_builds_schema_ordered_block() {
    let mut data = sample();
    data.ide.modal = "2".to_string();
    data.modal = Modal::Aereo(Aereo {
        nac: "PR".to_string(),
        matr: "ABC123".to_string(),
        n_voo: "AB1234".to_string(),
        c_aer_emb: "POA".to_string(),
        c_aer_des: "GRU".to_string(),
        d_voo: "2026-06-04".to_string(),
    });
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains("<infModal versaoModal=\"3.00\"><aereo>"));
    assert!(xml.contains(
        "<aereo><nac>PR</nac><matr>ABC123</matr><nVoo>AB1234</nVoo><cAerEmb>POA</cAerEmb><cAerDes>GRU</cAerDes><dVoo>2026-06-04</dVoo></aereo>"
    ));
    assert!(!xml.contains("<rodo>"));
}

#[test]
fn aquav_modal_builds_required_fields_and_optional_groups() {
    let mut data = sample();
    data.ide.modal = "3".to_string();
    data.modal = Modal::Aquav(Aquav {
        irin: "1234567890".to_string(),
        tp_emb: "06".to_string(),
        c_embar: "EMB001".to_string(),
        x_embar: "Navio Exemplo".to_string(),
        n_viag: "1".to_string(),
        c_prt_emb: "BRRIG".to_string(),
        c_prt_dest: "BRSSZ".to_string(),
        prt_trans: None,
        tp_nav: Some("1".to_string()),
        inf_term_carreg: vec![TermCarreg {
            c_term_carreg: "12345678".to_string(),
            x_term_carreg: "Terminal A".to_string(),
        }],
        inf_term_descarreg: vec![],
        inf_emb_comb: vec![],
        inf_unid_carga_vazia: vec![],
        inf_unid_transp_vazia: vec![],
        mmsi: Some("123456789".to_string()),
    });
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains("<infModal versaoModal=\"3.00\"><aquav>"));
    // Required fields appear in schema order, then optionals.
    assert!(xml.contains(
        "<aquav><irin>1234567890</irin><tpEmb>06</tpEmb><cEmbar>EMB001</cEmbar><xEmbar>Navio Exemplo</xEmbar><nViag>1</nViag><cPrtEmb>BRRIG</cPrtEmb><cPrtDest>BRSSZ</cPrtDest><tpNav>1</tpNav><infTermCarreg><cTermCarreg>12345678</cTermCarreg><xTermCarreg>Terminal A</xTermCarreg></infTermCarreg><MMSI>123456789</MMSI></aquav>"
    ));
}

#[test]
fn ferrov_modal_builds_trem_and_wagons() {
    let mut data = sample();
    data.ide.modal = "4".to_string();
    data.modal = Modal::Ferrov(Ferrov {
        trem: Trem {
            x_pref: "TREM01".to_string(),
            dh_trem: None,
            x_ori: "POA".to_string(),
            x_dest: "SPO".to_string(),
            q_vag: "2".to_string(),
        },
        vag: vec![
            Vag {
                peso_bc: "50.000".to_string(),
                peso_r: "48.500".to_string(),
                tp_vag: Some("HFE".to_string()),
                serie: "001".to_string(),
                n_vag: "12345".to_string(),
                n_seq: Some("1".to_string()),
                tu: "45.000".to_string(),
            },
            Vag {
                peso_bc: "60.000".to_string(),
                peso_r: "59.000".to_string(),
                tp_vag: None,
                serie: "002".to_string(),
                n_vag: "12346".to_string(),
                n_seq: None,
                tu: "55.000".to_string(),
            },
        ],
    });
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains("<infModal versaoModal=\"3.00\"><ferrov>"));
    assert!(xml.contains(
        "<ferrov><trem><xPref>TREM01</xPref><xOri>POA</xOri><xDest>SPO</xDest><qVag>2</qVag></trem>"
    ));
    // First wagon carries optional tpVag + nSeq; second omits them.
    assert!(xml.contains(
        "<vag><pesoBC>50.000</pesoBC><pesoR>48.500</pesoR><tpVag>HFE</tpVag><serie>001</serie><nVag>12345</nVag><nSeq>1</nSeq><TU>45.000</TU></vag>"
    ));
    assert!(xml.contains(
        "<vag><pesoBC>60.000</pesoBC><pesoR>59.000</pesoR><serie>002</serie><nVag>12346</nVag><TU>55.000</TU></vag>"
    ));
}

// ── XSD oficial ──────────────────────────────────────────────────────────────

/// Valida contra o XSD oficial: o envelope (ignorando só a `Signature`, que
/// entra na assinatura) **e** o `<rodo>`, que o schema principal não cobre
/// (`infModal` é `processContents="skip"`).
fn xsd_erros(xml: &str) -> Vec<String> {
    let mut erros: Vec<String> = match fiscal_xsd::schemas::mdfe().validate(xml) {
        Ok(()) => vec![],
        Err(e) => e.into_iter().filter(|m| !m.contains("Signature")).collect(),
    };
    if let (Some(a), Some(b)) = (xml.find("<rodo>"), xml.find("</rodo>")) {
        let frag = format!(
            "<rodo xmlns=\"http://www.portalfiscal.inf.br/mdfe\">{}",
            &xml[a + "<rodo>".len()..b + "</rodo>".len()]
        );
        if let Err(e) = fiscal_xsd::schemas::mdfe_rodoviario().validate(&frag) {
            erros.extend(e.into_iter().map(|m| format!("[rodo] {m}")));
        }
    }
    erros
}

#[test]
fn xsd_sample_sem_vale_pedagio_e_valido() {
    let xml = build_mdfe_xml(&sample()).unwrap();
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn xsd_vale_pedagio_usa_grupo_disp() {
    let mut data = sample();
    if let Modal::Rodo(r) = &mut data.modal {
        r.inf_antt.as_mut().unwrap().vale_ped = vec![ValePed {
            cnpj_forn: "99000111000165".to_string(),
            tax_id_pg: None,
            n_compra: "123456".to_string(),
            v_vale_ped: Some("20.00".to_string()),
            tp_vale_ped: "01".to_string(),
            categ_comb_veic: "02".to_string(),
        }];
    }
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains("<valePed><disp><CNPJForn>"), "{xml}");
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

fn inf_antt_mut(data: &mut MdfeBuildData) -> &mut InfAntt {
    match &mut data.modal {
        Modal::Rodo(r) => r.inf_antt.as_mut().unwrap(),
        _ => panic!("sample é rodoviário"),
    }
}

fn contratante_cnpj() -> InfContratante {
    InfContratante {
        x_nome: Some("INDUSTRIA CONTRATANTE SA".to_string()),
        tax_id: Some("11222333000181".to_string()),
        id_estrangeiro: None,
        inf_contrato: None,
    }
}

fn pagamento_a_vista() -> InfPag {
    InfPag {
        x_nome: Some("INDUSTRIA CONTRATANTE SA".to_string()),
        tax_id: Some("11222333000181".to_string()),
        id_estrangeiro: None,
        comp: vec![CompPag {
            tp_comp: "04".to_string(),
            v_comp: "1500.00".to_string(),
            x_comp: None,
        }],
        v_contrato: "1500.00".to_string(),
        ind_alto_desemp: false,
        ind_pag: "0".to_string(),
        v_adiant: None,
        ind_antecipa_adiant: false,
        inf_prazo: vec![],
        tp_antecip: None,
        inf_banc: InfBanc::Pix {
            chave: "pagamentos@contratante.com.br".to_string(),
        },
    }
}

#[test]
fn xsd_tp_transp_fica_entre_tp_emit_e_mod() {
    let mut data = sample();
    data.ide.tp_emit = "3".to_string();
    data.ide.tp_transp = Some("1".to_string());
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains("<tpEmit>3</tpEmit><tpTransp>1</tpTransp><mod>58</mod>"));
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn sem_tp_transp_nao_emite_a_tag() {
    let xml = build_mdfe_xml(&sample()).unwrap();
    assert!(!xml.contains("tpTransp"));
}

#[test]
fn xsd_contratante_e_pagamento_a_vista() {
    let mut data = sample();
    data.ide.tp_emit = "3".to_string();
    let antt = inf_antt_mut(&mut data);
    antt.inf_contratante = vec![contratante_cnpj()];
    antt.inf_pag = vec![pagamento_a_vista()];
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains(
        "<infContratante><xNome>INDUSTRIA CONTRATANTE SA</xNome><CNPJ>11222333000181</CNPJ></infContratante>"
    ));
    assert!(xml.contains("<infPag>"));
    assert!(xml.contains("<PIX>pagamentos@contratante.com.br</PIX>"));
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn xsd_pagamento_a_prazo_com_parcelas_e_banco() {
    let mut data = sample();
    let antt = inf_antt_mut(&mut data);
    let mut pag = pagamento_a_vista();
    pag.comp.push(CompPag {
        tp_comp: "99".to_string(),
        v_comp: "100.00".to_string(),
        x_comp: Some("TAXA DE CARREGAMENTO".to_string()),
    });
    pag.v_contrato = "1600.00".to_string();
    pag.ind_alto_desemp = true;
    pag.ind_pag = "1".to_string();
    pag.v_adiant = Some("400.00".to_string());
    pag.ind_antecipa_adiant = true;
    pag.inf_prazo = vec![
        InfPrazo {
            n_parcela: "001".to_string(),
            d_venc: "2026-07-10".to_string(),
            v_parcela: "600.00".to_string(),
        },
        InfPrazo {
            n_parcela: "002".to_string(),
            d_venc: "2026-08-10".to_string(),
            v_parcela: "600.00".to_string(),
        },
    ];
    pag.tp_antecip = Some("2".to_string());
    pag.inf_banc = InfBanc::Banco {
        cod_banco: "341".to_string(),
        cod_agencia: "1234".to_string(),
    };
    antt.inf_pag = vec![pag];
    let xml = build_mdfe_xml(&data).unwrap();
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn xsd_contratante_estrangeiro_e_contrato() {
    let mut data = sample();
    inf_antt_mut(&mut data).inf_contratante = vec![
        InfContratante {
            x_nome: Some("EMPRESA EXTERIOR LTDA".to_string()),
            tax_id: None,
            id_estrangeiro: Some("AR20123456789".to_string()),
            inf_contrato: Some(InfContrato {
                nro_contrato: "CT-2026-01".to_string(),
                v_contrato_global: "50000.00".to_string(),
            }),
        },
        InfContratante {
            x_nome: None,
            tax_id: Some("52998224725".to_string()),
            id_estrangeiro: None,
            inf_contrato: None,
        },
    ];
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains("<idEstrangeiro>AR20123456789</idEstrangeiro>"));
    assert!(xml.contains("<infContrato><NroContrato>CT-2026-01</NroContrato><vContratoGlobal>50000.00</vContratoGlobal></infContrato>"));
    assert!(xml.contains("<CPF>52998224725</CPF></infContratante>"));
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn xsd_antt_completo_respeita_a_ordem_do_schema() {
    // RNTRC, infCIOT, valePed, infContratante, infPag, nessa ordem.
    let mut data = sample();
    data.ide.tp_emit = "3".to_string();
    data.ide.tp_transp = Some("2".to_string());
    let antt = inf_antt_mut(&mut data);
    antt.inf_ciot = vec![InfCiot {
        ciot: "123456789012".to_string(),
        tax_id: "11222333000181".to_string(),
    }];
    antt.vale_ped = vec![
        ValePed {
            cnpj_forn: "99000111000165".to_string(),
            tax_id_pg: Some("11222333000181".to_string()),
            n_compra: "123456".to_string(),
            v_vale_ped: Some("20.00".to_string()),
            tp_vale_ped: "01".to_string(),
            categ_comb_veic: "02".to_string(),
        },
        ValePed {
            cnpj_forn: "99000111000165".to_string(),
            tax_id_pg: None,
            n_compra: "123457".to_string(),
            v_vale_ped: Some("30.00".to_string()),
            tp_vale_ped: "04".to_string(),
            categ_comb_veic: "02".to_string(),
        },
    ];
    antt.inf_contratante = vec![contratante_cnpj()];
    antt.inf_pag = vec![pagamento_a_vista()];
    let xml = build_mdfe_xml(&data).unwrap();
    // Um único <valePed> com dois <disp> e categCombVeic no fim.
    assert_eq!(xml.matches("<valePed>").count(), 1);
    assert_eq!(xml.matches("<disp>").count(), 2);
    assert!(xml.contains("<CNPJPg>11222333000181</CNPJPg>"));
    assert!(xml.contains("</disp><categCombVeic>02</categCombVeic></valePed>"));
    let pos = |n: &str| xml.find(n).unwrap_or_else(|| panic!("falta {n}"));
    assert!(pos("<RNTRC>") < pos("<infCIOT>"));
    assert!(pos("<infCIOT>") < pos("<valePed>"));
    assert!(pos("<valePed>") < pos("<infContratante>"));
    assert!(pos("<infContratante>") < pos("<infPag>"));
    assert!(pos("</infPag>") < pos("</infANTT>"));
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn xsd_prod_pred_simples_fica_entre_inf_doc_e_tot() {
    let mut data = sample();
    data.prod_pred = Some(ProdPred {
        tp_carga: "05".to_string(),
        x_prod: "AUTOPECAS".to_string(),
        c_ean: None,
        ncm: Some("87089990".to_string()),
        inf_lotacao: None,
    });
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains(
        "<prodPred><tpCarga>05</tpCarga><xProd>AUTOPECAS</xProd><NCM>87089990</NCM></prodPred>"
    ));
    let pos = |n: &str| xml.find(n).unwrap();
    assert!(pos("</infDoc>") < pos("<prodPred>"));
    assert!(pos("</prodPred>") < pos("<tot>"));
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn xsd_prod_pred_com_lotacao_cep_e_coordenadas() {
    let mut data = sample();
    data.prod_pred = Some(ProdPred {
        tp_carga: "01".to_string(),
        x_prod: "SOJA EM GRAOS".to_string(),
        c_ean: Some("SEM GTIN".to_string()),
        ncm: None,
        inf_lotacao: Some(InfLotacao {
            inf_local_carrega: LocalLotacao::Cep {
                cep: "90010000".to_string(),
            },
            inf_local_descarrega: LocalLotacao::Coordenadas {
                latitude: "-27.595378".to_string(),
                longitude: "-48.548050".to_string(),
            },
        }),
    });
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains("<infLocalCarrega><CEP>90010000</CEP></infLocalCarrega>"));
    assert!(xml.contains(
        "<infLocalDescarrega><latitude>-27.595378</latitude><longitude>-48.548050</longitude></infLocalDescarrega>"
    ));
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn sem_prod_pred_nao_emite_o_grupo() {
    let xml = build_mdfe_xml(&sample()).unwrap();
    assert!(!xml.contains("prodPred"));
}

#[test]
fn xsd_do_modal_rejeita_conteudo_invalido() {
    // Sem a validação do <rodo> o schema principal deixaria passar (skip).
    let mut data = sample();
    inf_antt_mut(&mut data).vale_ped = vec![ValePed {
        cnpj_forn: "99000111000165".to_string(),
        tax_id_pg: None,
        n_compra: "VP-9".to_string(), // o XSD só aceita dígitos
        v_vale_ped: Some("20.00".to_string()),
        tp_vale_ped: "01".to_string(),
        categ_comb_veic: "02".to_string(),
    }];
    let erros = xsd_erros(&build_mdfe_xml(&data).unwrap());
    assert!(
        erros
            .iter()
            .any(|e| e.starts_with("[rodo]") && e.contains("nCompra")),
        "{erros:?}"
    );
}

fn seguro_completo() -> Seguro {
    Seguro {
        inf_resp: InfRespSeg {
            resp_seg: "1".to_string(),
            cpf_cnpj: None,
        },
        inf_seg: Some(InfSeguradora {
            x_seg: "SEGURADORA TESTE".to_string(),
            cnpj: Some("33164021000100".to_string()),
        }),
        n_apol: Some("APOL123456".to_string()),
        n_aver: vec!["AVER0001".to_string(), "AVER0002".to_string()],
    }
}

#[test]
fn xsd_seguro_fica_entre_inf_doc_e_prod_pred() {
    let mut data = sample();
    data.seg = vec![seguro_completo()];
    data.prod_pred = Some(ProdPred {
        tp_carga: "05".to_string(),
        x_prod: "AUTOPECAS".to_string(),
        c_ean: None,
        ncm: None,
        inf_lotacao: None,
    });
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains(
        "<seg><infResp><respSeg>1</respSeg></infResp><infSeg><xSeg>SEGURADORA TESTE</xSeg><CNPJ>33164021000100</CNPJ></infSeg><nApol>APOL123456</nApol><nAver>AVER0001</nAver><nAver>AVER0002</nAver></seg>"
    ));
    let pos = |n: &str| xml.find(n).unwrap();
    assert!(pos("</infDoc>") < pos("<seg>"));
    assert!(pos("</seg>") < pos("<prodPred>"));
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn xsd_seguro_contratante_pj_pf_e_multiplos() {
    let mut data = sample();
    let mut pj = seguro_completo();
    pj.inf_resp = InfRespSeg {
        resp_seg: "2".to_string(),
        cpf_cnpj: Some("99000111000165".to_string()),
    };
    let mut pf = seguro_completo();
    pf.inf_resp = InfRespSeg {
        resp_seg: "2".to_string(),
        cpf_cnpj: Some("12345678909".to_string()),
    };
    pf.inf_seg = None;
    pf.n_aver.clear();
    data.seg = vec![pj, pf];
    let xml = build_mdfe_xml(&data).unwrap();
    assert!(xml.contains("<respSeg>2</respSeg><CNPJ>99000111000165</CNPJ>"));
    assert!(xml.contains("<respSeg>2</respSeg><CPF>12345678909</CPF>"));
    assert_eq!(xsd_erros(&xml), Vec::<String>::new());
}

#[test]
fn xsd_seguro_rejeita_valores_invalidos() {
    let mut data = sample();
    let mut s = seguro_completo();
    s.n_apol = Some("A".repeat(21)); // máx. 20
    s.inf_resp.resp_seg = "3".to_string(); // só 1 ou 2
    data.seg = vec![s];
    let erros = xsd_erros(&build_mdfe_xml(&data).unwrap());
    assert!(erros.iter().any(|e| e.contains("nApol")), "{erros:?}");
    assert!(erros.iter().any(|e| e.contains("respSeg")), "{erros:?}");
}

#[test]
fn sem_seguro_nao_emite_o_grupo() {
    let xml = build_mdfe_xml(&sample()).unwrap();
    assert!(!xml.contains("<seg>"));
}

//! String-based XML builder for the NFS-e Nacional DPS (leiaute 1.01).
//!
//! Block order (per `DPS_v1.01.xsd` / `infDPS`):
//!
//! ```text
//! DPS > infDPS[@Id] >
//!   tpAmb, dhEmi, verAplic, serie, nDPS, dCompet, tpEmit, cLocEmi,
//!   prest, toma?, serv, valores, IBSCBS?
//! ```
//!
//! No leiaute da NT 009 ([`LeiauteDps::Nt009`]) `finNFSe` entra entre `tpEmit`
//! e `cLocEmi` e o grupo `IBSCBS` muda (ver [`build_dps_xml_with`]).
//!
//! O `Id` é `DPS` + cLocEmi(7) + tpInsc(1) + inscrição(14) + serie(5) + nDPS(15)
//! = `DPS` + 42 dígitos (pattern `DPS[0-9]{42}`).

use fiscal_core::xml_utils::{TagContent, tag};

use crate::types::Documento;
use crate::types_nfse::*;

const NFSE_NAMESPACE: &str = "http://www.sped.fazenda.gov.br/nfse";
const NFSE_VERSION: &str = "1.01";

/// Build a complete unsigned `<DPS>` XML document from [`DpsBuildData`] in the
/// layout currently in production ([`LeiauteDps::Nt004`]).
pub fn build_dps_xml(data: &DpsBuildData) -> String {
    build_dps_xml_with(data, LeiauteDps::Nt004)
}

/// Build a complete unsigned `<DPS>` in the given [`LeiauteDps`].
///
/// NT 009: `infDPS` = tpAmb, dhEmi, verAplic, serie, nDPS, dCompet, tpEmit,
/// **finNFSe**, cLocEmi, prest, ...; `cServ` = cTribNac, cTribMun?, cNBS?,
/// xDescServ; `IBSCBS` sem finNFSe e com `valores>trib>{CST, cClassTrib,
/// gIBSCBS?{cCredPres?}}`.
pub fn build_dps_xml_with(data: &DpsBuildData, leiaute: LeiauteDps) -> String {
    let nt009 = leiaute == LeiauteDps::Nt009;
    let id = build_dps_id(&data.ide, &data.prest.doc);
    let dh_emi = format!("{}", data.ide.dh_emi.format("%Y-%m-%dT%H:%M:%S%:z"));
    let n_dps = data.ide.n_dps.to_string();

    let mut c = vec![
        tag("tpAmb", &[], TagContent::Text(&data.ide.tp_amb)),
        tag("dhEmi", &[], TagContent::Text(&dh_emi)),
        tag("verAplic", &[], TagContent::Text(&data.ide.ver_aplic)),
        tag("serie", &[], TagContent::Text(&data.ide.serie)),
        tag("nDPS", &[], TagContent::Text(&n_dps)),
        tag("dCompet", &[], TagContent::Text(&data.ide.d_compet)),
        tag("tpEmit", &[], TagContent::Text(&data.ide.tp_emit)),
    ];
    if nt009 {
        let fin = data.ibscbs.as_ref().map_or("0", |ib| ib.fin_nfse.as_str());
        c.push(tag("finNFSe", &[], TagContent::Text(fin)));
    }
    c.push(tag("cLocEmi", &[], TagContent::Text(&data.ide.c_loc_emi)));
    c.push(build_prest(&data.prest, &data.ide.tp_emit));
    if let Some(t) = &data.toma {
        c.push(build_pessoa("toma", t));
    }
    c.push(build_serv(&data.serv, nt009));
    c.push(build_valores(&data.valores));
    if let Some(ib) = &data.ibscbs {
        c.push(build_ibscbs(ib, nt009));
    }

    let inf = tag("infDPS", &[("Id", &id)], TagContent::Children(c));
    tag(
        "DPS",
        &[("xmlns", NFSE_NAMESPACE), ("versao", NFSE_VERSION)],
        TagContent::Children(vec![inf]),
    )
}

/// Build a NFS-e **cancelamento** event (`<pedRegEvento>`, tpEvento 101101).
///
/// `ch_nfse` é a chave de 50 dígitos; `c_motivo` o código (`1` erro de emissão,
/// `2` serviço não prestado, `9` outros) e `x_desc` a descrição. `tax_id` é o
/// CNPJ/CPF do autor. Retorna o XML **não assinado**.
pub fn build_nfse_cancelamento(
    ch_nfse: &str,
    tax_id: &str,
    c_motivo: &str,
    x_desc: &str,
    tp_amb: &str,
    dh_evento: &str,
) -> String {
    let id = format!("PRE{ch_nfse}101101");
    let autor = {
        let d: String = tax_id.chars().filter(|c| c.is_ascii_digit()).collect();
        if d.len() == 11 {
            tag("CPFAutor", &[], TagContent::Text(&d))
        } else {
            tag("CNPJAutor", &[], TagContent::Text(&d))
        }
    };
    let e = tag(
        "e101101",
        &[],
        TagContent::Children(vec![
            tag("xDesc", &[], TagContent::Text("Cancelamento de NFS-e")),
            tag("cMotivo", &[], TagContent::Text(c_motivo)),
            tag("xMotivo", &[], TagContent::Text(x_desc)),
        ]),
    );
    let inf = tag(
        "infPedReg",
        &[("Id", &id)],
        TagContent::Children(vec![
            tag("tpAmb", &[], TagContent::Text(tp_amb)),
            tag("verAplic", &[], TagContent::Text("dfehub-1.0")),
            tag("dhEvento", &[], TagContent::Text(dh_evento)),
            autor,
            tag("chNFSe", &[], TagContent::Text(ch_nfse)),
            e,
        ]),
    );
    tag(
        "pedRegEvento",
        &[("xmlns", NFSE_NAMESPACE), ("versao", NFSE_VERSION)],
        TagContent::Children(vec![inf]),
    )
}

/// `DPS` + cLocEmi(7) + tpInsc(1) + inscrição(14) + serie(5) + nDPS(15).
///
/// `tpInsc` no Id segue o manual NFS-e Nacional: **1 = CPF, 2 = CNPJ**
/// (oposto da intuição) — divergência causa rejeição E0004.
fn build_dps_id(ide: &IdeDps, doc: &Documento) -> String {
    let (tp_insc, insc) = match doc {
        Documento::Cnpj(v) => ("2", v.clone()),
        Documento::Cpf(v) => ("1", v.clone()),
    };
    format!(
        "DPS{:0>7}{tp_insc}{:0>14}{:0>5}{:0>15}",
        ide.c_loc_emi, insc, ide.serie, ide.n_dps
    )
}

fn build_doc(doc: &Documento) -> String {
    match doc {
        Documento::Cnpj(v) => tag("CNPJ", &[], TagContent::Text(v)),
        Documento::Cpf(v) => tag("CPF", &[], TagContent::Text(v)),
    }
}

fn build_ender(e: &EnderNac) -> String {
    // TCEndereco: <endNac>{cMun, CEP}</endNac> seguido de xLgr, nro, xCpl?, xBairro.
    let end_nac = tag(
        "endNac",
        &[],
        TagContent::Children(vec![
            tag("cMun", &[], TagContent::Text(&e.c_mun)),
            tag("CEP", &[], TagContent::Text(&e.cep)),
        ]),
    );
    let mut c = vec![
        end_nac,
        tag("xLgr", &[], TagContent::Text(&e.x_lgr)),
        tag("nro", &[], TagContent::Text(&e.nro)),
    ];
    if let Some(v) = &e.x_cpl {
        c.push(tag("xCpl", &[], TagContent::Text(v)));
    }
    c.push(tag("xBairro", &[], TagContent::Text(&e.x_bairro)));
    tag("end", &[], TagContent::Children(c))
}

fn build_prest(p: &Prestador, tp_emit: &str) -> String {
    let mut c = vec![build_doc(&p.doc)];
    if let Some(v) = &p.im {
        c.push(tag("IM", &[], TagContent::Text(v)));
    }
    // Sefin E0121: with tpEmit=1 the issuer is the prestador itself and its
    // name comes from the CNC, so xNome must not be sent.
    if tp_emit != "1" && !p.x_nome.trim().is_empty() {
        c.push(tag("xNome", &[], TagContent::Text(&p.x_nome)));
    }
    if let Some(e) = &p.end {
        c.push(build_ender(e));
    }
    if let Some(v) = &p.fone {
        c.push(tag("fone", &[], TagContent::Text(v)));
    }
    if let Some(v) = &p.email {
        c.push(tag("email", &[], TagContent::Text(v)));
    }
    let mut rt = vec![tag("opSimpNac", &[], TagContent::Text(&p.reg_trib.op_simp_nac))];
    if let Some(v) = &p.reg_trib.reg_ap_trib_sn {
        rt.push(tag("regApTribSN", &[], TagContent::Text(v)));
    }
    rt.push(tag("regEspTrib", &[], TagContent::Text(&p.reg_trib.reg_esp_trib)));
    c.push(tag("regTrib", &[], TagContent::Children(rt)));
    tag("prest", &[], TagContent::Children(c))
}

fn build_pessoa(tag_name: &str, p: &Pessoa) -> String {
    let mut c = vec![build_doc(&p.doc)];
    if let Some(v) = &p.im {
        c.push(tag("IM", &[], TagContent::Text(v)));
    }
    c.push(tag("xNome", &[], TagContent::Text(&p.x_nome)));
    if let Some(e) = &p.end {
        c.push(build_ender(e));
    }
    if let Some(v) = &p.fone {
        c.push(tag("fone", &[], TagContent::Text(v)));
    }
    if let Some(v) = &p.email {
        c.push(tag("email", &[], TagContent::Text(v)));
    }
    tag(tag_name, &[], TagContent::Children(c))
}

fn build_serv(s: &Servico, nt009: bool) -> String {
    let loc = tag(
        "locPrest",
        &[],
        TagContent::Children(vec![tag(
            "cLocPrestacao",
            &[],
            TagContent::Text(&s.c_loc_prestacao),
        )]),
    );
    let mut cserv = vec![tag("cTribNac", &[], TagContent::Text(&s.c_trib_nac))];
    if let Some(v) = &s.c_trib_mun {
        cserv.push(tag("cTribMun", &[], TagContent::Text(v)));
    }
    let x_desc_serv = tag("xDescServ", &[], TagContent::Text(&s.x_desc_serv));
    let c_nbs = s.c_nbs.as_ref().map(|v| tag("cNBS", &[], TagContent::Text(v)));
    // NT 009: cNBS precede xDescServ; no leiaute anterior vem depois.
    if nt009 {
        cserv.extend(c_nbs);
        cserv.push(x_desc_serv);
    } else {
        cserv.push(x_desc_serv);
        cserv.extend(c_nbs);
    }
    tag(
        "serv",
        &[],
        TagContent::Children(vec![loc, tag("cServ", &[], TagContent::Children(cserv))]),
    )
}

fn build_valores(v: &Valores) -> String {
    let v_serv_prest = tag(
        "vServPrest",
        &[],
        TagContent::Children(vec![tag("vServ", &[], TagContent::Text(&v.v_serv))]),
    );
    // tribMun: tribISSQN, (pAliq?), tpRetISSQN — pAliq precede tpRetISSQN no XSD.
    let mut trib_mun = vec![tag(
        "tribISSQN",
        &[],
        TagContent::Text(&v.trib.trib_mun.trib_issqn),
    )];
    trib_mun.push(tag(
        "tpRetISSQN",
        &[],
        TagContent::Text(&v.trib.trib_mun.tp_ret_issqn),
    ));
    if let Some(a) = &v.trib.trib_mun.p_aliq {
        trib_mun.push(tag("pAliq", &[], TagContent::Text(a)));
    }
    let mut trib_children = vec![tag("tribMun", &[], TagContent::Children(trib_mun))];
    if let Some(tf) = &v.trib.trib_fed {
        trib_children.push(build_trib_fed(tf));
    }
    trib_children.push(tag(
        "totTrib",
        &[],
        TagContent::Children(vec![match &v.trib.p_tot_trib_sn {
            Some(p) => tag("pTotTribSN", &[], TagContent::Text(p)),
            None => tag("indTotTrib", &[], TagContent::Text("0")),
        }]),
    ));
    let trib = tag("trib", &[], TagContent::Children(trib_children));
    tag(
        "valores",
        &[],
        TagContent::Children(vec![v_serv_prest, trib]),
    )
}

/// `<tribFed>` — PIS/COFINS + retenções CP/IRRF/CSLL.
fn build_trib_fed(tf: &TribFed) -> String {
    let mut c = Vec::new();
    if let Some(pc) = &tf.piscofins {
        let mut pcc = vec![tag("CST", &[], TagContent::Text(&pc.cst))];
        if let Some(x) = &pc.v_bc {
            pcc.push(tag("vBCPisCofins", &[], TagContent::Text(x)));
        }
        if let Some(x) = &pc.p_aliq_pis {
            pcc.push(tag("pAliqPis", &[], TagContent::Text(x)));
        }
        if let Some(x) = &pc.p_aliq_cofins {
            pcc.push(tag("pAliqCofins", &[], TagContent::Text(x)));
        }
        if let Some(x) = &pc.v_pis {
            pcc.push(tag("vPis", &[], TagContent::Text(x)));
        }
        if let Some(x) = &pc.v_cofins {
            pcc.push(tag("vCofins", &[], TagContent::Text(x)));
        }
        if let Some(x) = &pc.tp_ret {
            pcc.push(tag("tpRetPisCofins", &[], TagContent::Text(x)));
        }
        c.push(tag("piscofins", &[], TagContent::Children(pcc)));
    }
    if let Some(x) = &tf.v_ret_cp {
        c.push(tag("vRetCP", &[], TagContent::Text(x)));
    }
    if let Some(x) = &tf.v_ret_irrf {
        c.push(tag("vRetIRRF", &[], TagContent::Text(x)));
    }
    if let Some(x) = &tf.v_ret_csll {
        c.push(tag("vRetCSLL", &[], TagContent::Text(x)));
    }
    tag("tribFed", &[], TagContent::Children(c))
}

/// `<IBSCBS>` (TCRTCInfoIBSCBS) - declaração de IBS/CBS no nível de `infDPS`.
///
/// Sequência NT 004: finNFSe, indFinal?, cIndOp?, indDest,
/// valores>trib>gIBSCBS{CST, cClassTrib, cCredPres?}.
///
/// Sequência NT 009: indFinal?, cIndOp?, tpOper?, gRefNFSe?, tpEnteGov?, indDest,
/// dest?, bensMoveis*, valores>trib>{CST, cClassTrib,
/// gIBSCBS?{cCredPres?, gTribRegular?, gDif?}} (finNFSe vai em infDPS).
fn build_ibscbs(ib: &Ibscbs, nt009: bool) -> String {
    let t = |n: &str, v: &str| tag(n, &[], TagContent::Text(v));
    let mut c = Vec::new();
    if !nt009 {
        c.push(t("finNFSe", &ib.fin_nfse));
    }
    if let Some(x) = &ib.ind_final {
        c.push(t("indFinal", x));
    }
    if let Some(x) = &ib.c_ind_op {
        c.push(t("cIndOp", x));
    }
    if nt009 {
        if let Some(x) = &ib.tp_oper {
            c.push(t("tpOper", x));
        }
        if !ib.g_ref_nfse.is_empty() {
            let refs = ib.g_ref_nfse.iter().map(|k| t("refNFSe", k)).collect();
            c.push(tag("gRefNFSe", &[], TagContent::Children(refs)));
        }
        if let Some(x) = &ib.tp_ente_gov {
            c.push(t("tpEnteGov", x));
        }
    }
    c.push(t("indDest", &ib.ind_dest));
    if nt009 {
        if let Some(d) = &ib.dest {
            c.push(build_dest(d));
        }
        for b in &ib.bens_moveis {
            c.push(tag(
                "bensMoveis",
                &[],
                TagContent::Children(vec![
                    t("cNCMBemMovel", &b.c_ncm),
                    t("xNCMBemMovel", &b.x_ncm),
                    t("qtdNCMBemMovel", &b.qtd),
                ]),
            ));
        }
    }

    let cst = t("CST", &ib.cst);
    let c_class_trib = t("cClassTrib", &ib.c_class_trib);
    let c_cred_pres = ib.c_cred_pres.as_ref().map(|x| t("cCredPres", x));
    let trib_children = if nt009 {
        let mut g = Vec::new();
        g.extend(c_cred_pres);
        if let Some(r) = &ib.g_trib_regular {
            g.push(tag(
                "gTribRegular",
                &[],
                TagContent::Children(vec![t("CSTReg", &r.cst_reg), t("cClassTribReg", &r.c_class_trib_reg)]),
            ));
        }
        if let Some(d) = &ib.g_dif {
            g.push(tag(
                "gDif",
                &[],
                TagContent::Children(vec![
                    t("pDifUF", &d.p_dif_uf),
                    t("pDifMun", &d.p_dif_mun),
                    t("pDifCBS", &d.p_dif_cbs),
                ]),
            ));
        }
        let mut tr = vec![cst, c_class_trib];
        if !g.is_empty() {
            tr.push(tag("gIBSCBS", &[], TagContent::Children(g)));
        }
        tr
    } else {
        let mut sit = vec![cst, c_class_trib];
        sit.extend(c_cred_pres);
        vec![tag("gIBSCBS", &[], TagContent::Children(sit))]
    };
    let trib = tag("trib", &[], TagContent::Children(trib_children));
    let valores = tag("valores", &[], TagContent::Children(vec![trib]));
    c.push(valores);

    tag("IBSCBS", &[], TagContent::Children(c))
}

/// `<dest>` (TCRTCInfoDest).
fn build_dest(d: &DestIbscbs) -> String {
    let doc = match &d.doc {
        DocDest::Cnpj(v) => tag("CNPJ", &[], TagContent::Text(v)),
        DocDest::Cpf(v) => tag("CPF", &[], TagContent::Text(v)),
        DocDest::Nif(v) => tag("NIF", &[], TagContent::Text(v)),
        DocDest::CNaoNif(v) => tag("cNaoNIF", &[], TagContent::Text(v)),
    };
    let mut c = vec![doc, tag("xNome", &[], TagContent::Text(&d.x_nome))];
    if let Some(e) = &d.end {
        c.push(build_ender(e));
    }
    if let Some(v) = &d.fone {
        c.push(tag("fone", &[], TagContent::Text(v)));
    }
    if let Some(v) = &d.email {
        c.push(tag("email", &[], TagContent::Text(v)));
    }
    tag("dest", &[], TagContent::Children(c))
}

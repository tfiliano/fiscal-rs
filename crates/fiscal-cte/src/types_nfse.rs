//! Types for the NFS-e Nacional DPS (Declaração de Prestação de Serviço),
//! leiaute **1.01** (RTC — com grupo IBS/CBS da reforma).
//!
//! Documento separado (namespace `http://www.sped.fazenda.gov.br/nfse`),
//! REST (não SOAP). O emitente monta a `<DPS>`, assina `<infDPS>`, comprime e
//! envia ao SEFIN Nacional, que devolve a NFS-e (chave de 50 dígitos).
//!
//! Reusa `Documento` de [`crate::types`].

use serde::{Deserialize, Serialize};

#[cfg(feature = "ts")]
use ts_rs::TS;

use crate::types::Documento;

/// Root build data for a DPS document.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct DpsBuildData {
    pub ide: IdeDps,
    pub prest: Prestador,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toma: Option<Pessoa>,
    pub serv: Servico,
    pub valores: Valores,
    /// Grupo `IBSCBS` da reforma tributária (irmão de `valores` em `infDPS`).
    /// Opcional na transição; obrigatório quando o RTC entra em vigor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ibscbs: Option<Ibscbs>,
}

/// Leiaute do `infDPS` a gerar.
///
/// A NT SE/CGNFS-e 009 (XSD de 20/10/2026) mudou a sequência: `finNFSe` sai do
/// grupo `IBSCBS` e vira filho obrigatório de `infDPS` (antes de `cLocEmi`),
/// `CST`/`cClassTrib` sobem de `gIBSCBS` para `trib` e `cNBS` passa a vir
/// antes de `xDescServ`. A produção restrita já exige o novo (E1235 no
/// antigo); a produção segue no antigo até a virada (prevista para
/// 01/12/2026). O chamador escolhe por ambiente/data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub enum LeiauteDps {
    /// Leiaute vigente em produção até a virada da NT 009 (NT 004).
    #[default]
    Nt004,
    /// Leiaute da NT 009 v1.01 (produção restrita desde 20/10/2026).
    Nt009,
}

/// `<infDPS>` identification block. O `Id` (`DPS` + 42 dígitos) é derivado de
/// cLocEmi + tpInsc + inscrição + serie + nDPS.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct IdeDps {
    pub tp_amb: String,
    pub dh_emi: chrono::DateTime<chrono::FixedOffset>,
    #[serde(default = "ver_aplic_default")]
    pub ver_aplic: String,
    pub serie: String,
    pub n_dps: u64,
    /// `dCompet` — competência (AAAA-MM-DD).
    pub d_compet: String,
    /// `tpEmit` — `1` Prestador, `2` Tomador, `3` Intermediário.
    pub tp_emit: String,
    /// `cLocEmi` — código IBGE do município emitente (7 dígitos).
    pub c_loc_emi: String,
}

fn ver_aplic_default() -> String {
    "dfehub-1.0".into()
}

/// `<prest>` — prestador do serviço.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct Prestador {
    pub doc: Documento,
    /// `IM` — inscrição municipal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub im: Option<String>,
    /// `xNome` — razão social. Omitted from the XML when `tpEmit=1` (Sefin
    /// E0121: the name comes from the CNC) or when empty.
    pub x_nome: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<EnderNac>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    pub reg_trib: RegTrib,
}

/// `<regTrib>` — regime tributário do prestador.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct RegTrib {
    /// `opSimpNac` — `1` não optante, `2` MEI, `3` ME/EPP.
    pub op_simp_nac: String,
    /// `regApTribSN` — regime de apuração do SN (`1`/`2`/`3`); obrigatório
    /// para ME/EPP (`opSimpNac = 3`, Sefin E0166).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reg_ap_trib_sn: Option<String>,
    /// `regEspTrib` — regime especial de tributação (`0` nenhum, ...).
    pub reg_esp_trib: String,
}

/// `<toma>`/`<interm>` — pessoa (tomador/intermediário).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct Pessoa {
    pub doc: Documento,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub im: Option<String>,
    pub x_nome: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<EnderNac>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// `<endNac>` — endereço nacional.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct EnderNac {
    pub x_lgr: String,
    pub nro: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_cpl: Option<String>,
    pub x_bairro: String,
    /// `cMun` — código IBGE do município (7 dígitos).
    pub c_mun: String,
    pub cep: String,
}

/// `<serv>` — dados do serviço prestado.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct Servico {
    /// `cLocPrestacao` — município de prestação (IBGE).
    pub c_loc_prestacao: String,
    /// `cTribNac` — código de tributação nacional (lista nacional de serviços).
    pub c_trib_nac: String,
    /// `cTribMun` — código de tributação municipal (opcional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c_trib_mun: Option<String>,
    pub x_desc_serv: String,
    /// `cNBS` — código NBS (9 dígitos), exigido junto ao grupo IBS/CBS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c_nbs: Option<String>,
}

/// `<valores>` — valores e tributos.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct Valores {
    /// `vServ` — valor do serviço.
    pub v_serv: String,
    pub trib: Trib,
}

/// `<trib>` — tributação (ISSQN municipal + federal). O grupo IBS/CBS fica
/// fora de `trib` (é irmão de `valores` em `infDPS` — ver [`DpsBuildData::ibscbs`]).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct Trib {
    pub trib_mun: TribMun,
    /// `tribFed` — PIS/COFINS/IR/CSLL (opcional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trib_fed: Option<TribFed>,
    /// `pTotTribSN` — % aproximado dos tributos pela alíquota do SN. Para
    /// ME/EPP substitui o `indTotTrib` (Sefin E0712). `None` → `indTotTrib=0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p_tot_trib_sn: Option<String>,
}

/// `<tribMun>` — ISSQN.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct TribMun {
    /// `tribISSQN` — `1` operação tributável, `2` imunidade, `3` exportação,
    /// `4` não incidência.
    pub trib_issqn: String,
    /// `pAliq` — alíquota ISSQN (%). Obrigatória quando tribISSQN=1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p_aliq: Option<String>,
    /// `tpRetISSQN` — `1` não retido, `2` retido pelo tomador, `3` intermediário.
    pub tp_ret_issqn: String,
}

/// `<tribFed>` — tributos federais (PIS/COFINS + retenções CP/IRRF/CSLL).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct TribFed {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piscofins: Option<PisCofins>,
    /// `vRetCP` — valor retido de contribuição previdenciária.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v_ret_cp: Option<String>,
    /// `vRetIRRF` — valor retido de IRRF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v_ret_irrf: Option<String>,
    /// `vRetCSLL` — valor retido de CSLL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v_ret_csll: Option<String>,
}

/// `<piscofins>` — grupo PIS/COFINS dentro de `tribFed`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct PisCofins {
    /// `CST` do PIS/COFINS (2 dígitos).
    pub cst: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v_bc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p_aliq_pis: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p_aliq_cofins: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v_pis: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v_cofins: Option<String>,
    /// `tpRetPisCofins` — tipo de retenção (0..9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tp_ret: Option<String>,
}

/// `<IBSCBS>` (TCRTCInfoIBSCBS) - grupo declarado pelo emitente para IBS/CBS.
/// Irmão de `valores` em `infDPS`. A SEFIN calcula alíquotas/valores e os
/// devolve na NFS-e; a DPS apenas **declara** CST, classificação e contexto.
///
/// Os campos `tp_oper`, `g_ref_nfse`, `tp_ente_gov`, `dest`, `g_trib_regular`,
/// `g_dif` e `bens_moveis` só são emitidos no leiaute NT 009
/// ([`LeiauteDps::Nt009`]); o leiaute anterior os ignora.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct Ibscbs {
    /// `finNFSe` - finalidade de emissão (`0` normal). No leiaute NT 009 vai
    /// em `infDPS` (fora deste grupo); sem `IBSCBS`, o builder usa `0`.
    pub fin_nfse: String,
    /// `indFinal` - operação de uso/consumo pessoal (`0`/`1`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ind_final: Option<String>,
    /// `cIndOp` - código indicador da operação de fornecimento (6 dígitos).
    /// Opcional no XSD NT 009; no leiaute anterior é emitido se informado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c_ind_op: Option<String>,
    /// `tpOper` - tipo de operação com entes governamentais ou serviços sobre
    /// bens imóveis (`1`..`5`). Só NT 009.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tp_oper: Option<String>,
    /// `gRefNFSe/refNFSe` - chaves (50) das NFS-e referenciadas (até 99). Só NT 009.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub g_ref_nfse: Vec<String>,
    /// `tpEnteGov` - tipo de ente governamental (`1` União, `2` Estado,
    /// `3` DF, `4` Município). Só NT 009.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tp_ente_gov: Option<String>,
    /// `indDest` - a respeito do destinatário (`0` = próprio tomador,
    /// `1` = outro). O XSD NT 009 só aceita `0`/`1`.
    pub ind_dest: String,
    /// `dest` - destinatário, quando `indDest = 1`. Só NT 009.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dest: Option<DestIbscbs>,
    /// `bensMoveis` - bens móveis objeto de locação (até 1000). Só NT 009.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bens_moveis: Vec<BemMovel>,
    /// `CST` do IBS/CBS (3 dígitos).
    pub cst: String,
    /// `cClassTrib` - classificação tributária IBS/CBS (6 dígitos).
    pub c_class_trib: String,
    /// `cCredPres` - código de crédito presumido (opcional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c_cred_pres: Option<String>,
    /// `gIBSCBS/gTribRegular` - tributação regular. Só NT 009.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub g_trib_regular: Option<TribRegularIbscbs>,
    /// `gIBSCBS/gDif` - percentuais de diferimento. Só NT 009.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub g_dif: Option<DifIbscbs>,
}

/// Identificação do destinatário (`dest`): CNPJ, CPF, NIF ou motivo de não informação.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum DocDest {
    Cnpj(String),
    Cpf(String),
    /// Número de identificação fiscal no exterior (1 a 40 caracteres).
    Nif(String),
    /// `cNaoNIF`: `0` não informado na nota de origem, `1` dispensado, `2` não exigência.
    CNaoNif(String),
}

/// `<dest>` (TCRTCInfoDest).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct DestIbscbs {
    pub doc: DocDest,
    pub x_nome: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<EnderNac>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// `<gTribRegular>` - CST e classificação da tributação regular.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct TribRegularIbscbs {
    /// `CSTReg` (3 dígitos).
    pub cst_reg: String,
    /// `cClassTribReg` (6 dígitos).
    pub c_class_trib_reg: String,
}

/// `<gDif>` - percentuais de diferimento (formato `TSDec3V2`, ex.: `"50.00"`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct DifIbscbs {
    pub p_dif_uf: String,
    pub p_dif_mun: String,
    pub p_dif_cbs: String,
}

/// `<bensMoveis>` - bem móvel objeto de locação.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS), ts(export))]
pub struct BemMovel {
    /// `cNCMBemMovel` - NCM.
    pub c_ncm: String,
    /// `xNCMBemMovel` - descrição.
    pub x_ncm: String,
    /// `qtdNCMBemMovel` - quantidade (até 3 dígitos).
    pub qtd: String,
}

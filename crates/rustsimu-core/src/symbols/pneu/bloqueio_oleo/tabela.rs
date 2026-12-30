//! As peças do bloqueio e da pressão do óleo: o nome, as vias e os desenhos de cada uma.

use super::super::estados::desenhos;
use super::*;

#[rustfmt::skip]
pub(super) const PECAS: &[Peca] = &[
    (CORTE, "hyd.valve.shutoff", &["A", "B"], ["Válvula de bloqueio manual", "Manual shut-off valve"]),
    (RETENCAO_COM_MOLA, "hyd.valve.check_spring", &["2", "1"], ["Válvula de retenção com mola", "Spring-loaded check valve"]),
    (PILOTADA_ABRE, "hyd.valve.check_pilot_open", &["B", "A", "X"], ["Válvula de retenção pilotada para abrir", "Pilot-to-open check valve"]),
    (PILOTADA_ABRE_MOLA, "hyd.valve.check_pilot_open_spring", &["B", "A", "X"], ["Válvula de retenção pilotada para abrir, com mola", "Pilot-to-open check valve, spring-loaded"]),
    (PILOTADA_COM_DRENO, "hyd.valve.check_pilot_open_vented", &["B", "A", "X", "Y"], ["Válvula de retenção pilotada para abrir, com dreno", "Pilot-to-open check valve with drain"]),
    (DUPLA, "hyd.valve.double_check", &["A2", "B2", "A1", "B1"], ["Válvula de retenção dupla pilotada", "Double pilot-operated check valve"]),
    (DUPLA_MOLA, "hyd.valve.double_check_spring", &["A2", "B2", "A1", "B1"], ["Válvula de retenção dupla pilotada, com mola", "Double pilot-operated check valve, spring-loaded"]),
    (PILOTADA_FECHA, "hyd.valve.check_pilot_close", &["B", "A", "X"], ["Válvula de retenção pilotada para fechar", "Pilot-to-close check valve"]),
    (PILOTADA_FECHA_MOLA, "hyd.valve.check_pilot_close_spring", &["B", "A", "X"], ["Válvula de retenção pilotada para fechar, com mola", "Pilot-to-close check valve, spring-loaded"]),
    (ALTERNANCIA, "hyd.valve.shuttle", &["A1", "A2", "B"], ["Válvula de alternância (OU)", "Shuttle valve (OR)"]),
    (DUAS_PRESSOES, "hyd.valve.two_pressure", &["A1", "A2", "B"], ["Válvula de duas pressões (E)", "Two-pressure valve (AND)"]),
    (LIMITADORA_COM_RETENCAO, "hyd.valve.relief_check", &["P", "T"], ["Limitadora de pressão com retenção", "Pressure relief valve with check valve"]),
    (LIMITADORA_BALANCEADA, "hyd.valve.relief_balanced", &["P", "T"], ["Limitadora de pressão balanceada", "Balanced pressure relief valve"]),
    (LIMITADORA_DUPLA, "hyd.valve.relief_bidirectional", &["A", "B"], ["Limitadora de pressão bidirecional", "Bidirectional pressure relief valve"]),
    (LIMITADORA_PILOTADA, "hyd.valve.relief_piloted", &["P", "T"], ["Limitadora de pressão pilotada, com escoamento em T", "Pilot-operated relief valve, drained to T"]),
    (LIMITADORA_COM_DRENO, "hyd.valve.relief_piloted_drain", &["Y", "P", "T"], ["Limitadora de pressão pilotada, com dreno em Y", "Pilot-operated relief valve, external drain"]),
    (LIMITADORA_REMOTA, "hyd.valve.relief_piloted_remote", &["Y", "X", "P", "T"], ["Limitadora de pressão pilotada, com comando remoto", "Pilot-operated relief valve, remote control"]),
    (ANTICHOQUE, "hyd.valve.shock_anticavitation", &["A2", "B2", "A1", "T", "B1"], ["Válvula antichoque e anticavitação", "Shock and anti-cavitation valve"]),
    (CONTRABALANCO, "hyd.valve.counterbalance", &["P", "T", "X"], ["Válvula de contrabalanço", "Counterbalance valve"]),
    (CONTRABALANCO_SEM_T, "hyd.valve.counterbalance_vented", &["P", "T", "X"], ["Válvula de contrabalanço insensível a T", "Counterbalance valve, insensitive to T"]),
    (SEQUENCIA_COM_DRENO, "hyd.valve.sequence_drained", &["X", "P", "A"], ["Válvula de sequência com dreno em A", "Sequence valve, drained to A"]),
    (SEQUENCIA, "hyd.valve.sequence", &["X", "P", "A"], ["Válvula de sequência", "Sequence valve"]),
    (PRIORIDADE, "hyd.valve.priority_ls", &["CF", "EF", "P", "LS"], ["Válvula de prioridade com sensor de carga", "Load-sensing priority valve"]),
    (REDUTORA_FIXA, "hyd.valve.reducing_fixed", &["A", "P"], ["Redutora de pressão, fixa", "Pressure reducing valve, fixed"]),
    (REDUTORA, "hyd.valve.reducing", &["A", "P"], ["Redutora de pressão", "Pressure reducing valve"]),
    (REDUTORA_3_VIAS, "hyd.valve.reducing_3way", &["A", "P", "T"], ["Redutora de pressão de 3 vias", "3-way pressure reducing valve"]),
    (REDUTORA_PILOTADA, "hyd.valve.reducing_3way_piloted", &["A", "P", "T"], ["Redutora de pressão de 3 vias, pilotada", "3-way pressure reducing valve, pilot-operated"]),
    (COMANDO_MANUAL, "hyd.valve.pilot_joystick", &["P", "T", "X11", "X12", "X21", "X22"], ["Comando hidráulico manual de 2 canais", "2-channel hydraulic joystick"]),
    (MONTANTE_DETALHADO, "hyd.valve.compensator_upstream_detailed", &["X", "A", "P"], ["Compensador de pressão a montante, detalhado", "Upstream pressure compensator, detailed"]),
    (MONTANTE, "hyd.valve.compensator_upstream", &["X", "A", "P"], ["Compensador de pressão a montante", "Upstream pressure compensator"]),
    (JUSANTE_DETALHADO, "hyd.valve.compensator_downstream_detailed", &["X", "A", "P"], ["Compensador de pressão a jusante, detalhado", "Downstream pressure compensator, detailed"]),
    (JUSANTE, "hyd.valve.compensator_downstream", &["X", "A", "P"], ["Compensador de pressão a jusante", "Downstream pressure compensator"]),
    (CENTRO_ABERTO_DETALHADO, "hyd.valve.compensator_open_centre_detailed", &["X", "P", "T"], ["Compensador de centro aberto com sensor de carga, detalhado", "Load-sensing open-centre compensator, detailed"]),
    (CENTRO_ABERTO, "hyd.valve.compensator_open_centre", &["X", "P", "T"], ["Compensador de centro aberto com sensor de carga", "Load-sensing open-centre compensator"]),
    (FECHAMENTO_FIXO, "hyd.valve.compensator_closing_fixed", &["X", "Y", "A", "P"], ["Compensador de pressão de fechamento, fixo", "Normally open pressure compensator, fixed"]),
    (FECHAMENTO, "hyd.valve.compensator_closing", &["X", "Y", "A", "P"], ["Compensador de pressão de fechamento", "Normally open pressure compensator"]),
    (ABERTURA_FIXO, "hyd.valve.compensator_opening_fixed", &["X", "Y", "A", "P"], ["Compensador de pressão de abertura, fixo", "Normally closed pressure compensator, fixed"]),
    (ABERTURA, "hyd.valve.compensator_opening", &["X", "Y", "A", "P"], ["Compensador de pressão de abertura", "Normally closed pressure compensator"]),
    (CARTUCHO_ABRE, "hyd.valve.cartridge_opening", &["X", "A", "B"], ["Válvula de cartucho de abertura", "Cartridge valve, opening"]),
    (CARTUCHO_FECHA, "hyd.valve.cartridge_closing", &["X", "A", "B"], ["Válvula de cartucho de fechamento", "Cartridge valve, closing"]),
];

/// Os desenhos de cada uma, em ficheiros com este nome: o repouso, e os outros estados pela ordem em
/// que [`super::estado`] os conta.
pub(super) fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        CORTE => {
            desenhos!("hidraulica": "hydraulic_shutoff_valve_rest", "hydraulic_shutoff_valve_act")
        }
        RETENCAO_COM_MOLA => {
            desenhos!("hidraulica": "hydraulic_check_valve_spring_rest", "hydraulic_check_valve_spring_act")
        }
        PILOTADA_ABRE => {
            desenhos!("hidraulica": "hydraulic_check_valve_pilot_open_rest", "hydraulic_check_valve_pilot_open_act")
        }
        PILOTADA_ABRE_MOLA => {
            desenhos!("hidraulica": "hydraulic_check_valve_pilot_open_spring_rest", "hydraulic_check_valve_pilot_open_spring_act")
        }
        PILOTADA_COM_DRENO => {
            desenhos!("hidraulica": "hydraulic_check_valve_pilot_open_vented_rest", "hydraulic_check_valve_pilot_open_vented_act")
        }
        DUPLA => {
            desenhos!("hidraulica": "hydraulic_double_check_valve_rest", "hydraulic_double_check_valve_left", "hydraulic_double_check_valve_right")
        }
        DUPLA_MOLA => {
            desenhos!("hidraulica": "hydraulic_double_check_valve_spring_rest", "hydraulic_double_check_valve_spring_left", "hydraulic_double_check_valve_spring_right")
        }
        PILOTADA_FECHA => {
            desenhos!("hidraulica": "hydraulic_check_valve_pilot_close_rest", "hydraulic_check_valve_pilot_close_act")
        }
        PILOTADA_FECHA_MOLA => {
            desenhos!("hidraulica": "hydraulic_check_valve_pilot_close_spring_rest", "hydraulic_check_valve_pilot_close_spring_act")
        }
        ALTERNANCIA => {
            desenhos!("hidraulica": "hydraulic_shuttle_valve_rest", "hydraulic_shuttle_valve_act")
        }
        DUAS_PRESSOES => {
            desenhos!("hidraulica": "hydraulic_two_pressure_valve_rest", "hydraulic_two_pressure_valve_left", "hydraulic_two_pressure_valve_right")
        }
        LIMITADORA_COM_RETENCAO => {
            desenhos!("hidraulica": "hydraulic_relief_valve_check_rest", "hydraulic_relief_valve_check_act", "hydraulic_relief_valve_check_free")
        }
        LIMITADORA_BALANCEADA => {
            desenhos!("hidraulica": "hydraulic_relief_valve_balanced_rest", "hydraulic_relief_valve_balanced_act", "hydraulic_relief_valve_balanced_free")
        }
        LIMITADORA_DUPLA => {
            desenhos!("hidraulica": "hydraulic_relief_valve_bidirectional_rest", "hydraulic_relief_valve_bidirectional_act", "hydraulic_relief_valve_bidirectional_reverse")
        }
        LIMITADORA_PILOTADA => {
            desenhos!("hidraulica": "hydraulic_relief_valve_piloted_rest", "hydraulic_relief_valve_piloted_act")
        }
        LIMITADORA_COM_DRENO => {
            desenhos!("hidraulica": "hydraulic_relief_valve_piloted_drain_rest", "hydraulic_relief_valve_piloted_drain_act")
        }
        LIMITADORA_REMOTA => {
            desenhos!("hidraulica": "hydraulic_relief_valve_piloted_remote_rest", "hydraulic_relief_valve_piloted_remote_act")
        }
        ANTICHOQUE => {
            desenhos!("hidraulica": "hydraulic_shock_anticavitation_valve_rest", "hydraulic_shock_anticavitation_valve_relief_left", "hydraulic_shock_anticavitation_valve_relief_right", "hydraulic_shock_anticavitation_valve_refill_left", "hydraulic_shock_anticavitation_valve_refill_right")
        }
        CONTRABALANCO => {
            desenhos!("hidraulica": "hydraulic_counterbalance_valve_rest", "hydraulic_counterbalance_valve_act", "hydraulic_counterbalance_valve_free")
        }
        CONTRABALANCO_SEM_T => {
            desenhos!("hidraulica": "hydraulic_counterbalance_valve_vented_rest", "hydraulic_counterbalance_valve_vented_act", "hydraulic_counterbalance_valve_vented_free")
        }
        SEQUENCIA_COM_DRENO => {
            desenhos!("hidraulica": "hydraulic_sequence_valve_drained_rest", "hydraulic_sequence_valve_drained_act")
        }
        SEQUENCIA => {
            desenhos!("hidraulica": "hydraulic_sequence_valve_rest", "hydraulic_sequence_valve_act")
        }
        PRIORIDADE => {
            desenhos!("hidraulica": "hydraulic_priority_valve_ls_rest", "hydraulic_priority_valve_ls_act")
        }
        REDUTORA_FIXA => {
            desenhos!("hidraulica": "hydraulic_reducing_valve_fixed_rest", "hydraulic_reducing_valve_fixed_act")
        }
        REDUTORA => {
            desenhos!("hidraulica": "hydraulic_reducing_valve_rest", "hydraulic_reducing_valve_act")
        }
        REDUTORA_3_VIAS => {
            desenhos!("hidraulica": "hydraulic_reducing_valve_3way_rest", "hydraulic_reducing_valve_3way_act", "hydraulic_reducing_valve_3way_relief")
        }
        REDUTORA_PILOTADA => {
            desenhos!("hidraulica": "hydraulic_reducing_valve_3way_piloted_rest", "hydraulic_reducing_valve_3way_piloted_act", "hydraulic_reducing_valve_3way_piloted_relief")
        }
        COMANDO_MANUAL => {
            desenhos!("hidraulica": "hydraulic_pilot_joystick_rest", "hydraulic_pilot_joystick_1_left", "hydraulic_pilot_joystick_1_right", "hydraulic_pilot_joystick_2_left", "hydraulic_pilot_joystick_2_right")
        }
        MONTANTE_DETALHADO => {
            desenhos!("hidraulica": "hydraulic_compensator_upstream_detailed_rest", "hydraulic_compensator_upstream_detailed_act")
        }
        MONTANTE => {
            desenhos!("hidraulica": "hydraulic_compensator_upstream_rest", "hydraulic_compensator_upstream_act")
        }
        JUSANTE_DETALHADO => {
            desenhos!("hidraulica": "hydraulic_compensator_downstream_detailed_rest", "hydraulic_compensator_downstream_detailed_act")
        }
        JUSANTE => {
            desenhos!("hidraulica": "hydraulic_compensator_downstream_rest", "hydraulic_compensator_downstream_act")
        }
        CENTRO_ABERTO_DETALHADO => {
            desenhos!("hidraulica": "hydraulic_compensator_open_centre_detailed_rest", "hydraulic_compensator_open_centre_detailed_act")
        }
        CENTRO_ABERTO => {
            desenhos!("hidraulica": "hydraulic_compensator_open_centre_rest", "hydraulic_compensator_open_centre_act")
        }
        FECHAMENTO_FIXO => {
            desenhos!("hidraulica": "hydraulic_compensator_closing_fixed_rest", "hydraulic_compensator_closing_fixed_act")
        }
        FECHAMENTO => {
            desenhos!("hidraulica": "hydraulic_compensator_closing_rest", "hydraulic_compensator_closing_act")
        }
        ABERTURA_FIXO => {
            desenhos!("hidraulica": "hydraulic_compensator_opening_fixed_rest", "hydraulic_compensator_opening_fixed_act")
        }
        ABERTURA => {
            desenhos!("hidraulica": "hydraulic_compensator_opening_rest", "hydraulic_compensator_opening_act")
        }
        CARTUCHO_ABRE => {
            desenhos!("hidraulica": "hydraulic_cartridge_opening_rest", "hydraulic_cartridge_opening_act", "hydraulic_cartridge_opening_limited")
        }
        CARTUCHO_FECHA => {
            desenhos!("hidraulica": "hydraulic_cartridge_closing_rest", "hydraulic_cartridge_closing_act", "hydraulic_cartridge_closing_limited")
        }
        _ => return None,
    })
}

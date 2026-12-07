//! Reports for [`crate::water::DiversionRequirement`] and
//! [`crate::tertiary::TertiaryBlock`].

use std::fmt;

use crate::tertiary::TertiaryBlock;
use crate::water::DiversionRequirement;

impl fmt::Display for DiversionRequirement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Diversion requirement, KP-01 efficiency chain")?;
        writeln!(
            f,
            "  irrigated area              {:>10.1} ha",
            self.area.value()
        )?;
        writeln!(
            f,
            "  net field requirement NFR   {:>10.3} mm/day",
            self.net_field_requirement.value()
        )?;
        writeln!(
            f,
            "  tertiary efficiency         {:>10.3}",
            self.efficiency.tertiary.value()
        )?;
        writeln!(
            f,
            "  at tertiary offtake         {:>10.3} mm/day",
            self.at_tertiary_offtake.value()
        )?;
        writeln!(
            f,
            "  secondary efficiency        {:>10.3}",
            self.efficiency.secondary.value()
        )?;
        writeln!(
            f,
            "  at secondary head           {:>10.3} mm/day",
            self.at_secondary_head.value()
        )?;
        writeln!(
            f,
            "  primary efficiency          {:>10.3}",
            self.efficiency.primary.value()
        )?;
        writeln!(
            f,
            "  diversion requirement DR    {:>10.3} mm/day",
            self.at_intake.value()
        )?;
        writeln!(
            f,
            "  overall efficiency          {:>10.3}",
            self.overall_efficiency
        )?;
        writeln!(
            f,
            "  unit discharge at intake    {:>10.3} l/s/ha",
            self.unit_discharge_lps_per_ha
        )?;
        writeln!(
            f,
            "  intake discharge            {:>10.3} m³/s ({:.1} l/s)",
            self.intake_discharge.value(),
            self.intake_discharge.as_litres_per_second()
        )?;
        write!(
            f,
            "  tertiary offtake discharge  {:>10.3} m³/s ({:.1} l/s)",
            self.tertiary_offtake_discharge.value(),
            self.tertiary_offtake_discharge.as_litres_per_second()
        )
    }
}

impl fmt::Display for TertiaryBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Tertiary block (petak tersier) assessment, KP-01 and KP-07"
        )?;
        writeln!(
            f,
            "  block area                  {:>10.1} ha",
            self.area.value()
        )?;
        writeln!(
            f,
            "  tertiary channel length     {:>10.0} m",
            self.tertiary_channel_length.value()
        )?;
        writeln!(
            f,
            "  longest quaternary channel  {:>10.0} m",
            self.quaternary_channel_length.value()
        )?;
        writeln!(
            f,
            "  quaternary blocks required  {:>10}",
            self.quaternary_blocks
        )?;
        writeln!(
            f,
            "  mean quaternary block area  {:>10.2} ha",
            self.mean_quaternary_area.value()
        )?;
        writeln!(f, "Checks")?;
        for check in &self.checks {
            writeln!(f, "  {check}")?;
        }
        write!(
            f,
            "Overall: {}",
            if self.all_checks_pass() {
                "all checks pass"
            } else {
                "one or more checks FAIL, see above"
            }
        )
    }
}

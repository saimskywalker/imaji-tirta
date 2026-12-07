//! Report for [`crate::design::ChannelDesign`].

use std::fmt;

use crate::design::ChannelDesign;

impl fmt::Display for ChannelDesign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let g = self.flow.geometry;
        writeln!(f, "Trapezoidal canal section, KP-03 uniform flow design")?;
        writeln!(
            f,
            "  design discharge Q       {:>10.4} m³/s",
            self.design_discharge.value()
        )?;
        writeln!(
            f,
            "  bed slope S              {:>10.6} m/m",
            self.flow.slope.value()
        )?;
        writeln!(
            f,
            "  side slope m             {:>10.3} h:1v",
            self.section.side_slope.value()
        )?;
        writeln!(
            f,
            "  roughness n              {:>10.4} s/m^(1/3)",
            self.flow.roughness.value()
        )?;
        writeln!(
            f,
            "  bed width b              {:>10.3} m",
            self.bed_width.value()
        )?;
        writeln!(
            f,
            "  flow depth h             {:>10.3} m",
            self.flow_depth.value()
        )?;
        writeln!(
            f,
            "  b/h ratio                {:>10.3}",
            self.bed_width_depth_ratio
        )?;
        writeln!(f, "  flow area A              {:>10.3} m²", g.area.value())?;
        writeln!(
            f,
            "  wetted perimeter P       {:>10.3} m",
            g.wetted_perimeter.value()
        )?;
        writeln!(
            f,
            "  hydraulic radius R       {:>10.3} m",
            g.hydraulic_radius.value()
        )?;
        writeln!(
            f,
            "  top width T              {:>10.3} m",
            self.top_width.value()
        )?;
        writeln!(
            f,
            "  hydraulic depth D = A/T  {:>10.3} m",
            g.hydraulic_depth.value()
        )?;
        writeln!(
            f,
            "  mean velocity V          {:>10.3} m/s",
            self.flow.velocity.value()
        )?;
        writeln!(
            f,
            "  Froude number Fr         {:>10.3}  {}",
            self.flow.froude_number, self.flow.regime
        )?;
        writeln!(
            f,
            "  freeboard F              {:>10.3} m",
            self.freeboard.value()
        )?;
        writeln!(
            f,
            "  total depth h + F        {:>10.3} m",
            self.total_depth.value()
        )?;
        writeln!(
            f,
            "  width at bank level      {:>10.3} m",
            self.top_width_at_bank.value()
        )?;
        writeln!(
            f,
            "  computed discharge       {:>10.4} m³/s",
            self.computed_discharge.value()
        )?;
        writeln!(
            f,
            "  solver iterations        {:>10}",
            self.solver_iterations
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

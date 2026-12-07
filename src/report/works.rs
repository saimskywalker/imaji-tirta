//! Reports for [`crate::structures::StraightDrop`] and
//! [`crate::conduit::ConduitHeadLoss`].

use std::fmt;

use crate::conduit::ConduitHeadLoss;
use crate::structures::StraightDrop;

impl fmt::Display for StraightDrop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Straight drop structure, KP-04 basic case")?;
        writeln!(
            f,
            "  unit discharge q       {:>9.4} m³/s per m",
            self.unit_discharge
        )?;
        writeln!(
            f,
            "  drop height dz         {:>9.3} m",
            self.drop_height.value()
        )?;
        writeln!(
            f,
            "  critical depth yc      {:>9.3} m",
            self.critical_depth.value()
        )?;
        writeln!(f, "  drop number D          {:>9.5}", self.drop_number)?;
        writeln!(
            f,
            "  nappe length Ld        {:>9.3} m",
            self.nappe_length.value()
        )?;
        writeln!(
            f,
            "  pool depth yp          {:>9.3} m",
            self.pool_depth.value()
        )?;
        writeln!(
            f,
            "  toe depth y1           {:>9.3} m",
            self.toe_depth.value()
        )?;
        writeln!(
            f,
            "  sequent depth y2       {:>9.3} m",
            self.sequent_depth.value()
        )?;
        writeln!(
            f,
            "  jump length            {:>9.3} m",
            self.jump_length.value()
        )?;
        writeln!(
            f,
            "  basin length           {:>9.3} m",
            self.basin_length.value()
        )?;
        write!(
            f,
            "  energy loss            {:>9.3} m",
            self.energy_loss.value()
        )
    }
}

impl fmt::Display for ConduitHeadLoss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Culvert or siphon head loss, KP-04, barrel running full")?;
        writeln!(f, "  barrel                 {}", self.barrel)?;
        writeln!(
            f,
            "  discharge Q            {:>9.4} m³/s",
            self.discharge.value()
        )?;
        writeln!(f, "  barrel length L        {:>9.2} m", self.length.value())?;
        writeln!(
            f,
            "  flow area A            {:>9.4} m²",
            self.flow_area.value()
        )?;
        writeln!(
            f,
            "  hydraulic radius R     {:>9.4} m",
            self.hydraulic_radius.value()
        )?;
        writeln!(
            f,
            "  velocity V             {:>9.3} m/s",
            self.velocity.value()
        )?;
        writeln!(
            f,
            "  velocity head V²/2g    {:>9.4} m",
            self.velocity_head.value()
        )?;
        writeln!(
            f,
            "  entry loss             {:>9.4} m",
            self.entry_loss.value()
        )?;
        writeln!(
            f,
            "  bend loss              {:>9.4} m",
            self.bend_loss.value()
        )?;
        writeln!(
            f,
            "  friction loss          {:>9.4} m",
            self.friction_loss.value()
        )?;
        writeln!(
            f,
            "  exit loss              {:>9.4} m",
            self.exit_loss.value()
        )?;
        writeln!(
            f,
            "  total head loss H      {:>9.4} m",
            self.total_head_loss.value()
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

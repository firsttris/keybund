import type { Check, Report } from "../bindings";
import { planFor } from "./render";
import { sshConfigChecks } from "./ssh-config";
import { type MockState, msg } from "./state";

export function doctorReport(state: MockState): Report {
  const plan = planFor(state);
  const checks: Check[] = [
    state.doctorIncludeOnTop
      ? { id: "ssh-include", status: "ok", title: msg("doctor_sshInclude_ok"), detail: null, fix: null }
      : {
          id: "ssh-include",
          status: "error",
          title: msg("doctor_sshInclude_notTop"),
          detail: msg("doctor_sshInclude_notTop_detail"),
          fix: { type: "move_ssh_include" },
        },
    { id: "ssh-dir-perms", status: "ok", title: msg("doctor_sshDir_ok", { mode: "700" }), detail: null, fix: null },
    { id: "key-perms", status: "ok", title: msg("doctor_keyPerms_ok"), detail: null, fix: null },
    { id: "git-env", status: "ok", title: msg("doctor_gitEnv_ok"), detail: null, fix: null },
    { id: "agent", status: "ok", title: msg("doctor_agent_ok"), detail: msg("doctor_agent_keys", { n: 3 }), fix: null },
    { id: "add-keys", status: "ok", title: msg("doctor_addKeys_ok"), detail: null, fix: null },
    plan.changes.length === 0
      ? { id: "configs", status: "ok", title: msg("doctor_configs_ok"), detail: null, fix: null }
      : {
          id: "configs",
          status: "warn",
          title: msg("doctor_configs_stale", { n: plan.changes.length }),
          detail: msg("common_text", { text: plan.changes.map((c) => c.path).join(", ") }),
          fix: { type: "apply" },
        },
    ...sshConfigChecks(state),
    ...dolphinChecks(state),
  ];
  return { checks };
}

function dolphinChecks(state: MockState): Check[] {
  const v = state.dolphinLibssh;
  if (!v) return [];
  const [, minor, patch] = v.split(".").map(Number);
  const ok = minor > 10 || (minor === 10 && patch >= 2) || state.settings.absolute_ssh_include;
  return [
    ok
      ? { id: "dolphin", status: "ok", title: msg("doctor_dolphin_ok", { version: v }), detail: null, fix: null }
      : {
          id: "dolphin",
          status: "warn",
          title: msg("doctor_dolphin_old", { version: v }),
          detail: msg("doctor_dolphin_old_detail"),
          fix: { type: "absolute_ssh_include" },
        },
  ];
}

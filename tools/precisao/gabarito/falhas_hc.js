// The known failures of the Healthchecks suite on Windows (step 0, Parada 1, adjustment a): the Python execution
// ruler accepts the suite's exit 1 only when the failures are exactly these. Same 29 in the 2.4e run and in both
// runs of step 0 (30/11/2026):
//  - 26 ERROR with AttributeError: module 'socket' has no attribute 'AF_UNIX', raised at
//    hc/integrations/signal/transport.py:130 (Windows has no AF_UNIX);
//  - 2 ERROR with ValueError: Invalid format string, raised at hc/accounts/management/commands/
//    senddeletionscheduled.py:39 (strftime("%B %-d, %Y"): Windows does not take %-d);
//  - 1 FAIL, test_get_status_handles_autumn_dst_transition (hc/api/tests/test_check_model.py:450).
//
//   node tools/precisao/gabarito/falhas_hc.js <execucao-hc.log>   prints the check; exit 0 if exactly the known set
'use strict';

const SIGNAL = 'hc.integrations.signal.tests.';
const STRFTIME_ERRORS = ['test_it_notifies_channel', 'test_it_skips_email_channels_of_team_members']
  .map(t => 'hc.accounts.tests.test_senddeletionscheduled.SendDeletionScheduledTestCase.' + t);
const AF_UNIX_ERRORS = [
  ...['test_it_checks_jsonrpc_id', 'test_it_does_not_escape_special_characters', 'test_it_does_not_show_more_than_10_other_checks',
    'test_it_handles_error_code', 'test_it_handles_missing_jsonrpc_id', 'test_it_handles_null_data', 'test_it_handles_oserror',
    'test_it_handles_other_checks_with_no_last_ping', 'test_it_handles_rate_limit_failure', 'test_it_handles_reason_fail',
    'test_it_handles_special_characters', 'test_it_handles_unexpected_payload', 'test_it_handles_unregistered_and_null_number',
    'test_it_handles_unregistered_failure', 'test_it_handles_username', 'test_it_lists_other_down_checks',
    'test_it_reports_down_duration', 'test_it_retries_network_failure', 'test_it_shows_all_other_checks_up_note',
    'test_it_shows_cron_schedule_and_tz', 'test_it_shows_exitstatus', 'test_it_shows_oncalendar_schedule_and_tz', 'test_it_works',
  ].map(t => SIGNAL + 'test_notify.NotifySignalTestCase.' + t),
  ...['test_it_checks_jsonrpc_id', 'test_it_removes_protocol_prefix', 'test_it_works'].map(t => SIGNAL + 'test_signal_captcha.SignalCaptchaTestCase.' + t),
];
const DST_FAIL = 'hc.api.tests.test_check_model.CheckModelTestCase.test_get_status_handles_autumn_dst_transition';
const KNOWN = [...AF_UNIX_ERRORS, ...STRFTIME_ERRORS].map(t => `ERROR ${t}`).concat(`FAIL ${DST_FAIL}`).sort();
/** Each known failure's reason: two patterns its traceback must have. */
const REASON = t => STRFTIME_ERRORS.includes(t)
  ? [/senddeletionscheduled\.py", line 39,/, /ValueError: Invalid format string/]
  : AF_UNIX_ERRORS.includes(t) ? [/signal[\\/]transport\.py", line 130,/, /AttributeError: module 'socket' has no attribute 'AF_UNIX'/]
  : t === DST_FAIL ? [/test_check_model\.py", line 450,/, /AssertionError: 'down' != 'up'/] : null;

/** The failures in a unittest log, each as { kind: 'ERROR'|'FAIL', test, block } (block = its traceback). */
function failures(log) {
  const out = [];
  const blocks = log.replace(/\r\n/g, '\n').split(/^={20,}\n/m).slice(1);
  for (const b of blocks) {
    const m = b.match(/^(ERROR|FAIL): \S+ \(([^)]+)\)/);
    if (m) out.push({ kind: m[1], test: m[2], block: b.split(/^-{20,}\nRan \d+ tests/m)[0] });
  }
  return out;
}

/** Whether the failures of the log are exactly the known ones, each for the known reason. */
function check(log) {
  const found = failures(log);
  const problems = [];
  const seen = found.map(f => `${f.kind} ${f.test}`).sort();
  for (const k of seen) if (!KNOWN.includes(k)) problems.push(`nova: ${k}`);
  for (const k of KNOWN) if (!seen.includes(k)) problems.push(`faltou: ${k}`);
  if (new Set(seen).size !== seen.length) problems.push('falha repetida no log');
  for (const f of found) {
    const r = REASON(f.test);
    if (r && !r.every(re => re.test(f.block))) problems.push(`motivo diferente: ${f.kind} ${f.test}`);
  }
  const summary = (log.match(/^(OK|FAILED)\b.*$/m) ?? [null])[0];
  return { ok: problems.length === 0, falhas: seen, problemas: problems, resumo: summary };
}

module.exports = { KNOWN, failures, check };

if (require.main === module) {
  const r = check(require('fs').readFileSync(process.argv[2], 'utf8'));
  console.log(JSON.stringify({ ok: r.ok, falhas: r.falhas.length, problemas: r.problemas, resumo: r.resumo }));
  process.exit(r.ok ? 0 : 1);
}

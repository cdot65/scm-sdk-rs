"""Regressions for honest source preparation, without executing inherited gates."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

import check_phase

ROOT = Path(__file__).resolve().parents[1]


class PreparationBoundaryTests(unittest.TestCase):
    def test_legacy_phase_cli_stops_before_any_qualification(self):
        self.assertFalse((ROOT / 'docs/checks').exists())
        result = subprocess.run([sys.executable, str(ROOT / 'tools/check_phase.py'), '--phase', '25',
                                 '--verification-only', '--contracts-only'], capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Legacy phase qualification is disabled', result.stdout + result.stderr)
        self.assertNotIn('"command":', result.stdout)
        self.assertFalse((ROOT / 'docs/checks').exists())

    def test_original_assertion_inventory_remains_complete_and_unaccepted(self):
        coverage = json.loads((ROOT / 'docs/verification-coverage.json').read_text())
        assertions = coverage['source_assertions']
        new_commands = [item['command'] for item in coverage['new_destination_preparation_checks']]
        current_full = check_phase.commands_for(25)
        current_ci = check_phase.ci_commands_for(25)
        self.assertEqual([item['source_command'] for item in assertions],
                         [command for command in current_full if command not in new_commands])
        self.assertEqual([item['source_command'] for item in assertions if item['source_ci_contract_subset']],
                         [command for command in current_ci if command not in new_commands])
        self.assertEqual([command for command in current_full if command in new_commands], new_commands)
        self.assertEqual([command for command in current_ci if command in new_commands], new_commands)
        self.assertEqual(len({item['id'] for item in assertions}), len(assertions))
        self.assertTrue(all(item['disposition'] in ('not_executed_for_destination', 'reused_unchanged_impact',
                                                  'executed_focused_superset') for item in assertions))
        for item in assertions:
            if item['disposition'] == 'reused_unchanged_impact':
                self.assertEqual(item['original_evidence']['source_commit'],
                                 coverage['source_selection_equivalence']['previous_selection'])
                self.assertEqual(item['original_evidence']['status'], 'success')
                self.assertIn('scripts/check-rust.py', item['source_command'])
        status = json.loads((ROOT / 'docs/verification-status.json').read_text())
        self.assertFalse(status['legacy_phase_gates']['enabled'])
        self.assertFalse(status['ordinary_ci']['enabled'])
        self.assertFalse(status['publishing']['enabled'])
        self.assertTrue(status['private_material']['status'].startswith('blocked'))


if __name__ == '__main__':
    unittest.main()

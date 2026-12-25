"""The generator of the time zone tables (`tools/geo/make_zone_tables.py`): one name per Windows zone and country."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools" / "geo"))

import make_zone_tables as made  # noqa: E402

WINDOWS = """windowsZones:table(nofallback){
    mapTimezones{
        "India Standard Time"{
            001{"Asia/Calcutta"}
            IN{"Asia/Calcutta"}
        }
        "W. Europe Standard Time"{
            001{"Europe/Berlin"}
            DE{"Europe/Berlin Europe/Busingen"}
        }
        "Eastern Standard Time"{
            001{"America/New_York"}
            US{
                "America/New_York America/Detroit"
                " America/Kentucky/Monticello"
            }
        }
        "Central Standard Time"{
            001{"America/Chicago"}
            US{"America/Chicago"}
        }
    }
}
"""
TYPES = """timezoneTypes:table(nofallback){
    typeAlias{
        timezone{
            "Asia:Kolkata"{"Asia/Calcutta"}
        }
    }
    typeMap{
    }
}
"""


class ZoneTables(unittest.TestCase):
    def setUp(self):
        with tempfile.TemporaryDirectory() as folder:
            for name, text in (("windowsZones.txt", WINDOWS), ("timezoneTypes.txt", TYPES)):
                (Path(folder) / name).write_text(text, encoding="utf-8")
            self.names = made.Names(Path(folder))

    def test_a_zone_has_the_name_chrome_shows(self):
        for country, zone, shown in (
            ("DE", "Europe/Busingen", "Europe/Berlin"),
            ("IN", "Asia/Kolkata", "Asia/Calcutta"),
            ("US", "America/Kentucky/Monticello", "America/New_York"),
        ):
            self.assertEqual(self.names.shown(country, zone), shown)

    def test_the_zone_of_most_people_comes_first_and_foreign_clocks_are_left_out(self):
        places = [("US", 41.85, -87.65, 9_000, "America/Chicago"), ("US", 40.71, -74.01, 8_000, "America/New_York"),
                  ("US", 42.33, -83.05, 2_000, "America/Detroit"), ("US", 1.0, 1.0, 99_999, "Asia/Kolkata")]
        zones, near = made.tables(self.names, places)
        ours = [line.split("\t") for line in zones if line.startswith("US\t")]
        self.assertEqual([row[1] for row in ours[:2]], ["America/New_York", "America/Chicago"])
        self.assertIn("America/Detroit", ours[0][2].split(" "))
        self.assertEqual(near, ["US\tAmerica/New_York\t4071,-7401 4233,-8305", "US\tAmerica/Chicago\t4185,-8765"])


if __name__ == "__main__":
    unittest.main()

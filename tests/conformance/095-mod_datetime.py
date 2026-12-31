# archx: dialect=compat, version=1
# conformance: xfail [E0507] Python's `datetime` module is not bundled; `std.time` provides time functions instead
import datetime
print(datetime.date(2020, 1, 1).year)

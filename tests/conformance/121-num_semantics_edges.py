# archx: dialect=compat, version=1
def main():
    print(7 // 3, -7 // 3, 7 // -3, -7 // -3)
    print(7 % 3, -7 % 3, 7 % -3, -7 % -3)
    print(divmod(7, 3), divmod(-7, 3), divmod(7, -3), divmod(-7, -3))
    print(divmod(5, 2), divmod(-5, 2), divmod(5, -2), divmod(-5, -2))
    print(7.0 // 3.0, -7.0 // 3.0, 7.0 // -3.0, -7.0 // -3.0)
    print(7.0 % 3.0, -7.0 % 3.0, 7.0 % -3.0, -7.0 % -3.0)
    print(7.5 // 2.0, -7.5 // 2.0, 7.5 % 2.0, -7.5 % 2.0)
    print(5.0 % float('inf'), -5.0 % float('inf'), 5.0 % float('-inf'), -5.0 % float('-inf'))
    print(5.0 // float('inf'), -5.0 // float('inf'))
    print(7 / 2, -7 / 2, 1 / 3, 2 / 3, 10 / 3, -10 / 3)
    print(9223372036854775807 / 2, 9223372036854775807 // 2, -9223372036854775807 // 2)
    print(9223372036854775807 % 2, -9223372036854775807 % 2)
    print((10 ** 20) / 3, (2 ** 100) / (3 ** 50))
    print(2 ** 10, 2 ** 0, 2 ** -2, (-2) ** 3, (-2) ** -3)
    print(0 ** 0, 0 ** 1, 1 ** -1, (-1) ** -1, (-1) ** -2)
    print(2 ** 62, 2 ** 63, 2 ** 64, 10 ** 30, (-2) ** 63)
    print(2 ** 100 // 3, 2 ** 100 % 3, -(2 ** 100) // 3, -(2 ** 100) % 3)
    print((10 ** 30) ** -1, (10 ** 30) ** -3)
    print(2 ** 0.5, 4.0 ** 0.5, 2.0 ** -3, 2.0 ** -1075)
    print((-1.0) ** 1024, (-1.0) ** 1025, (-0.0) ** 3, (-0.0) ** 2)
    print(0.0 ** 0.0, (-0.0) ** 0.0, 0.0 ** 2.5, 2.0 ** 1000)
    print(0.0 / 1.0, -0.0, str(-0.0), -0.0 == 0.0, 0.0 * -1.0, -0.0 + 0.0)
    print(-0.0 + -0.0, -(-0.0), -0.0 * -1.0, -0.0 / 1.0, -0.0 / -1.0, abs(-0.0))
    print(float('inf'), float('-inf'), float('nan'))
    print(float('nan') == float('nan'), float('nan') != float('nan'), float('nan') < 1.0)
    print(float('nan') > 1.0, float('nan') <= 1.0, float('nan') >= 1.0)
    print(float('nan') == 1, float('nan') != 1, float('inf') > 1.0, float('-inf') < 1.0)
    print(float('inf') == float('inf'), float('inf') + float('-inf') != float('inf') + float('-inf'))
    print(1e308 * 10.0 == float('inf'), -1e308 * 10.0 == float('-inf'))
    print(float('1e-400'), float('1e400'), float('  inf  '), float('Infinity'), float('-NaN'))
    print(float(' 1.5 '), float('+2'), float('-.5'), float('1_000.5'))
    print(int('42'), int(' -17 '), int('+5'), int('1_000'))
    print(int(3.9), int(-3.9), int(-3.0), int(0.9), int(-0.9), int(1e15))
    print(int(-0.0), int(2.9999999999999996), int(-2.9999999999999996))
    print(int(-9223372036854775808.0), int(9223372036854774784.0))
    print(float(5), float(-5), float(2 ** 53 + 1), float(2 ** 60 + 12345))
    print(float(10 ** 30 + 1), float(10 ** 30 + 123456789), float(-(10 ** 30 + 1)))
    print((2 ** 53 + 1) == float(2 ** 53), (2 ** 53 + 1) > float(2 ** 53))
    print(9007199254740993 > 9007199254740992.0, 9007199254740993 == 9007199254740992.0)
    print(9007199254740993 < 9007199254740994.0, 9007199254740993 == 9007199254740992.5)
    print(10 ** 30 == 1e30, 10 ** 30 > 1e30, 10 ** 30 < 1e30, 1e30 == 10 ** 30)
    print(10 ** 400 > float('inf'), 10 ** 400 < float('inf'), 10 ** 400 == float('inf'))
    print(-(10 ** 400) > float('-inf'), -(10 ** 400) < float('-inf'))
    print(round(2.5), round(3.5), round(-2.5), round(-3.5), round(0.5), round(-0.5))
    print(round(2.675, 2), round(1.005, 2), round(2.567, 2), round(-2.567, 2))
    print(round(1.2345, 2), round(1.2345, 3), round(123.456, -1), round(0.0, 5), round(-0.0, 5))
    print(round(1234, -2), round(1250, -2), round(15, -1), round(25, -1), round(-15, -1), round(-25, -1))
    print(round(123456789012345678, -1), round(123456789012345678, -2))
    print(round(1234567890123456789, 0), round(1234567890123456789, 5))
    print(round(5.0, 0), round(-0.4, 0), round(-0.0, 0), round(2, 0))
    print(round(1e300, 10), round(1e300, 400), round(1e-300, -400), round(1e-300, 10))
    print(round(float('inf'), 10), round(float('-inf'), -10), round(float('nan'), 0) != round(float('nan'), 0))
    x = 2.675
    d = 2
    print(round(x, d), round(x, -1), round(float('nan'), d) != round(float('nan'), d))
    n = -2
    print(round(1234, n), round(15, n), round(-15, n))
    print(round(-7.239170728756835e+63, -25), round(1.4728304071258164e+79, -5))
    print(round(9.027236225722824e+238, -20))
    print(0.1 + 0.2, 0.1 * 3.0, 1e16 + 1.0, 1e16 + 2.0, 1e-323 / 10.0)
    print(1e15, 1e16, 1e17, 1e-4, 1e-5, 1.5e16, 1.5e-5)
    print(1234567890123456.0, 12345678901234567.0, 9999999999999998.0)
    print(0.000123, 0.0000123, -1e-5, -1e-4)
    print(2.2250738585072014e-308, 5e-324, 1.7976931348623157e308)
    print(12345678901234567890, 1 << 65, (1 << 65) >> 3, -(1 << 65) >> 3)
    print(2 ** 100 + 3 ** 50, 2 ** 100 - 3 ** 50, 2 ** 100 * 3 ** 50)
    print(-(2 ** 100) // 7, -(2 ** 100) % 7, (2 ** 100) // -7, (2 ** 100) % -7)
    try:
        print(7 // 0)
    except ZeroDivisionError:
        print('ZeroDivisionError://')
    try:
        print(7 % 0)
    except ZeroDivisionError:
        print('ZeroDivisionError:%')
    try:
        print(7.0 // 0.0, 7.0 % 0.0)
    except ZeroDivisionError:
        print('ZeroDivisionError:float')
    try:
        print(1 / 0)
    except ZeroDivisionError:
        print('ZeroDivisionError:/')
    try:
        print(0 ** -1)
    except ZeroDivisionError:
        print('ZeroDivisionError:intpow')
    try:
        print(0.0 ** -1.0)
    except ZeroDivisionError:
        print('ZeroDivisionError:floatpow')
    try:
        print(2.0 ** 1024)
    except OverflowError:
        print('OverflowError:pow')
    try:
        print(float(10 ** 400))
    except OverflowError:
        print('OverflowError:floatbig')
    try:
        print((10 ** 400) + 0.0)
    except OverflowError:
        print('OverflowError:mixedbig')
    try:
        print(int(float('inf')))
    except OverflowError:
        print('OverflowError:intinf')
    print(6.0 % -3.0, -6.0 % 3.0, -5.0 // float('inf'), 5.0 // float('-inf'))
    print(1.727414120987218e-179 // -2.651519284816759e+199)
    print(690848264825564125285108252478782501020120333796207859976 // 16886731087192614258)
    print(690848264825564125285108252478782501020120333796207859976 % 16886731087192614258)
    try:
        print(int(float('nan')))
    except ValueError:
        print('ValueError:intnan')
    try:
        print(round(float('inf')))
    except OverflowError:
        print('OverflowError:roundinf')
    try:
        print(round(float('nan')))
    except ValueError:
        print('ValueError:roundnan')
    try:
        print(7 % 0.0)
    except ZeroDivisionError:
        print('ZeroDivisionError:mixedmod')
    print(-7 % 3.0, 7 % -3.0, -7.0 // 3, 7 // 3.0)
    print(divmod(9223372036854775807, -7), divmod(-9223372036854775807, 7))
    print(round(2.675, 2) == 2.67, round(2.5) == 2, round(3.5) == 4)
main()

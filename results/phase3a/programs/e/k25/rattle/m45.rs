pub fn mix_45(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(62);
    acc = helper_45_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1765);
    acc = helper_45_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1766);
    acc = helper_45_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1767);
    acc = helper_45_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1768);
    acc = helper_45_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1769);
    acc = helper_45_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1770);
    acc = helper_45_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1771);
    acc = helper_45_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1772);
    acc = helper_45_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1773);
    acc = helper_45_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1774);
    acc = helper_45_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1775);
    acc = helper_45_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1776);
    acc = helper_45_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1777);
    acc = helper_45_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1778);
    acc = helper_45_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1779);
    acc = helper_45_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1780);
    acc = helper_45_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1781);
    acc = helper_45_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1782);
    acc = helper_45_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1783);
    acc = helper_45_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1784);
    acc = helper_45_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1785);
    acc = helper_45_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1786);
    acc = helper_45_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1787);
    acc = helper_45_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1788);
    acc = helper_45_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1789);
    acc = helper_45_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1790);
    acc = helper_45_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1791);
    acc = helper_45_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1792);
    acc = helper_45_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1793);
    acc = helper_45_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1794);
    acc = helper_45_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1795);
    acc = helper_45_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1796);
    acc = helper_45_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1797);
    acc = helper_45_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1798);
    acc = helper_45_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1799);
    acc = helper_45_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1800);
    acc
}

pub fn helper_45_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(45);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1395)
}

pub fn helper_45_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(46);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1396)
}

pub fn helper_45_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(47);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1397)
}

pub fn helper_45_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(48);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1398)
}

pub fn helper_45_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(49);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1399)
}

pub fn helper_45_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(50);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1400)
}

pub fn helper_45_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(51);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1401)
}

pub fn helper_45_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(52);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1402)
}

pub fn helper_45_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(53);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1403)
}

pub fn helper_45_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(54);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1404)
}

pub fn helper_45_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(55);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1405)
}

pub fn helper_45_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(56);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1406)
}

pub fn helper_45_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(57);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1407)
}

pub fn helper_45_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(58);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1408)
}

pub fn helper_45_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(59);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1409)
}

pub fn helper_45_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(60);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1410)
}

pub fn helper_45_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(61);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1411)
}

pub fn helper_45_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(62);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1412)
}

pub fn helper_45_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(63);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1413)
}

pub fn helper_45_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(64);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1414)
}

pub fn helper_45_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(65);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1415)
}

pub fn helper_45_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(66);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1416)
}

pub fn helper_45_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(67);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1417)
}

pub fn helper_45_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(68);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1418)
}

pub fn helper_45_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(69);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1419)
}

pub fn helper_45_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(70);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1420)
}

pub fn helper_45_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(71);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1421)
}

pub fn helper_45_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(72);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1422)
}

pub fn helper_45_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(73);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1423)
}

pub fn helper_45_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(74);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1424)
}

pub fn helper_45_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(75);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1425)
}

pub fn helper_45_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(76);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1426)
}

pub fn helper_45_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(77);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1427)
}

pub fn helper_45_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(78);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1428)
}

pub fn helper_45_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(79);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1429)
}

pub fn helper_45_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(80);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1430)
}

pub fn mix_42(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(59);
    acc = helper_42_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1714);
    acc = helper_42_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1715);
    acc = helper_42_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1716);
    acc = helper_42_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1717);
    acc = helper_42_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1718);
    acc = helper_42_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1719);
    acc = helper_42_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1720);
    acc = helper_42_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1721);
    acc = helper_42_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1722);
    acc = helper_42_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1723);
    acc = helper_42_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1724);
    acc = helper_42_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1725);
    acc = helper_42_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1726);
    acc = helper_42_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1727);
    acc = helper_42_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1728);
    acc = helper_42_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1729);
    acc = helper_42_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1730);
    acc = helper_42_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1731);
    acc = helper_42_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1732);
    acc = helper_42_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1733);
    acc = helper_42_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1734);
    acc = helper_42_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1735);
    acc = helper_42_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1736);
    acc = helper_42_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1737);
    acc = helper_42_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1738);
    acc = helper_42_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1739);
    acc = helper_42_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1740);
    acc = helper_42_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1741);
    acc = helper_42_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1742);
    acc = helper_42_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1743);
    acc = helper_42_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1744);
    acc = helper_42_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1745);
    acc = helper_42_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1746);
    acc = helper_42_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1747);
    acc = helper_42_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1748);
    acc = helper_42_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1749);
    acc
}

pub fn helper_42_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(42);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1302)
}

pub fn helper_42_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(43);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1303)
}

pub fn helper_42_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(44);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1304)
}

pub fn helper_42_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(45);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1305)
}

pub fn helper_42_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(46);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1306)
}

pub fn helper_42_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(47);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1307)
}

pub fn helper_42_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(48);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1308)
}

pub fn helper_42_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(49);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1309)
}

pub fn helper_42_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(50);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1310)
}

pub fn helper_42_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(51);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1311)
}

pub fn helper_42_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(52);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1312)
}

pub fn helper_42_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(53);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1313)
}

pub fn helper_42_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(54);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1314)
}

pub fn helper_42_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(55);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1315)
}

pub fn helper_42_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(56);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1316)
}

pub fn helper_42_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(57);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1317)
}

pub fn helper_42_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(58);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1318)
}

pub fn helper_42_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(59);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1319)
}

pub fn helper_42_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(60);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1320)
}

pub fn helper_42_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(61);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1321)
}

pub fn helper_42_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(62);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1322)
}

pub fn helper_42_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(63);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1323)
}

pub fn helper_42_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(64);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1324)
}

pub fn helper_42_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(65);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1325)
}

pub fn helper_42_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(66);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1326)
}

pub fn helper_42_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(67);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1327)
}

pub fn helper_42_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(68);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1328)
}

pub fn helper_42_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(69);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1329)
}

pub fn helper_42_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(70);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1330)
}

pub fn helper_42_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(71);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1331)
}

pub fn helper_42_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(72);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1332)
}

pub fn helper_42_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(73);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1333)
}

pub fn helper_42_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(74);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1334)
}

pub fn helper_42_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(75);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1335)
}

pub fn helper_42_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(76);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1336)
}

pub fn helper_42_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(77);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1337)
}

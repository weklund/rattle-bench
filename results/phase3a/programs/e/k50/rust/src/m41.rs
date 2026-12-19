pub fn mix_41(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(58);
    acc = helper_41_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1697);
    acc = helper_41_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1698);
    acc = helper_41_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1699);
    acc = helper_41_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1700);
    acc = helper_41_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1701);
    acc = helper_41_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1702);
    acc = helper_41_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1703);
    acc = helper_41_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1704);
    acc = helper_41_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1705);
    acc = helper_41_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1706);
    acc = helper_41_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1707);
    acc = helper_41_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1708);
    acc = helper_41_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1709);
    acc = helper_41_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1710);
    acc = helper_41_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1711);
    acc = helper_41_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1712);
    acc = helper_41_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1713);
    acc = helper_41_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1714);
    acc = helper_41_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1715);
    acc = helper_41_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1716);
    acc = helper_41_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1717);
    acc = helper_41_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1718);
    acc = helper_41_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1719);
    acc = helper_41_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1720);
    acc = helper_41_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1721);
    acc = helper_41_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1722);
    acc = helper_41_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1723);
    acc = helper_41_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1724);
    acc = helper_41_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1725);
    acc = helper_41_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1726);
    acc = helper_41_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1727);
    acc = helper_41_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1728);
    acc = helper_41_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1729);
    acc = helper_41_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1730);
    acc = helper_41_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1731);
    acc = helper_41_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1732);
    acc
}

pub fn helper_41_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(41);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1271)
}

pub fn helper_41_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(42);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1272)
}

pub fn helper_41_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(43);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1273)
}

pub fn helper_41_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(44);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1274)
}

pub fn helper_41_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(45);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1275)
}

pub fn helper_41_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(46);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1276)
}

pub fn helper_41_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(47);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1277)
}

pub fn helper_41_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(48);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1278)
}

pub fn helper_41_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(49);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1279)
}

pub fn helper_41_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(50);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1280)
}

pub fn helper_41_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(51);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1281)
}

pub fn helper_41_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(52);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1282)
}

pub fn helper_41_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(53);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1283)
}

pub fn helper_41_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(54);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1284)
}

pub fn helper_41_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(55);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1285)
}

pub fn helper_41_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(56);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1286)
}

pub fn helper_41_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(57);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1287)
}

pub fn helper_41_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(58);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1288)
}

pub fn helper_41_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(59);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1289)
}

pub fn helper_41_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(60);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1290)
}

pub fn helper_41_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(61);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1291)
}

pub fn helper_41_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(62);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1292)
}

pub fn helper_41_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(63);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1293)
}

pub fn helper_41_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(64);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1294)
}

pub fn helper_41_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(65);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1295)
}

pub fn helper_41_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(66);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1296)
}

pub fn helper_41_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(67);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1297)
}

pub fn helper_41_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(68);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1298)
}

pub fn helper_41_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(69);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1299)
}

pub fn helper_41_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(70);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1300)
}

pub fn helper_41_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(71);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1301)
}

pub fn helper_41_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(72);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1302)
}

pub fn helper_41_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(73);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1303)
}

pub fn helper_41_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(74);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1304)
}

pub fn helper_41_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(75);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1305)
}

pub fn helper_41_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(76);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1306)
}

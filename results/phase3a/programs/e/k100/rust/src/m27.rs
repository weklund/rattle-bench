pub fn mix_27(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(44);
    acc = helper_27_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1459);
    acc = helper_27_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1460);
    acc = helper_27_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1461);
    acc = helper_27_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1462);
    acc = helper_27_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1463);
    acc = helper_27_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1464);
    acc = helper_27_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1465);
    acc = helper_27_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1466);
    acc = helper_27_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1467);
    acc = helper_27_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1468);
    acc = helper_27_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1469);
    acc = helper_27_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1470);
    acc = helper_27_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1471);
    acc = helper_27_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1472);
    acc = helper_27_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1473);
    acc = helper_27_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1474);
    acc = helper_27_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1475);
    acc = helper_27_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1476);
    acc = helper_27_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1477);
    acc = helper_27_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1478);
    acc = helper_27_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1479);
    acc = helper_27_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1480);
    acc = helper_27_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1481);
    acc = helper_27_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1482);
    acc = helper_27_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1483);
    acc = helper_27_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1484);
    acc = helper_27_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1485);
    acc = helper_27_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1486);
    acc = helper_27_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1487);
    acc = helper_27_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1488);
    acc = helper_27_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1489);
    acc = helper_27_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1490);
    acc = helper_27_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1491);
    acc = helper_27_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1492);
    acc = helper_27_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1493);
    acc = helper_27_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1494);
    acc
}

pub fn helper_27_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(27);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 837)
}

pub fn helper_27_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(28);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 838)
}

pub fn helper_27_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(29);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 839)
}

pub fn helper_27_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(30);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 840)
}

pub fn helper_27_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(31);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 841)
}

pub fn helper_27_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(32);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 842)
}

pub fn helper_27_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(33);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 843)
}

pub fn helper_27_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(34);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 844)
}

pub fn helper_27_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(35);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 845)
}

pub fn helper_27_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(36);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 846)
}

pub fn helper_27_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(37);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 847)
}

pub fn helper_27_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(38);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 848)
}

pub fn helper_27_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(39);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 849)
}

pub fn helper_27_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(40);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 850)
}

pub fn helper_27_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(41);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 851)
}

pub fn helper_27_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(42);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 852)
}

pub fn helper_27_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(43);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 853)
}

pub fn helper_27_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(44);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 854)
}

pub fn helper_27_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(45);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 855)
}

pub fn helper_27_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(46);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 856)
}

pub fn helper_27_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(47);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 857)
}

pub fn helper_27_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(48);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 858)
}

pub fn helper_27_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(49);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 859)
}

pub fn helper_27_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(50);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 860)
}

pub fn helper_27_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(51);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 861)
}

pub fn helper_27_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(52);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 862)
}

pub fn helper_27_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(53);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 863)
}

pub fn helper_27_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(54);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 864)
}

pub fn helper_27_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(55);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 865)
}

pub fn helper_27_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(56);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 866)
}

pub fn helper_27_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(57);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 867)
}

pub fn helper_27_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(58);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 868)
}

pub fn helper_27_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(59);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 869)
}

pub fn helper_27_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(60);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 870)
}

pub fn helper_27_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(61);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 871)
}

pub fn helper_27_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(62);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 872)
}

pub fn mix_28(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(45);
    acc = helper_28_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1476);
    acc = helper_28_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1477);
    acc = helper_28_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1478);
    acc = helper_28_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1479);
    acc = helper_28_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1480);
    acc = helper_28_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1481);
    acc = helper_28_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1482);
    acc = helper_28_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1483);
    acc = helper_28_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1484);
    acc = helper_28_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1485);
    acc = helper_28_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1486);
    acc = helper_28_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1487);
    acc = helper_28_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1488);
    acc = helper_28_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1489);
    acc = helper_28_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1490);
    acc = helper_28_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1491);
    acc = helper_28_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1492);
    acc = helper_28_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1493);
    acc = helper_28_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1494);
    acc = helper_28_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1495);
    acc = helper_28_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1496);
    acc = helper_28_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1497);
    acc = helper_28_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1498);
    acc = helper_28_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1499);
    acc = helper_28_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1500);
    acc = helper_28_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1501);
    acc = helper_28_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1502);
    acc = helper_28_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1503);
    acc = helper_28_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1504);
    acc = helper_28_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1505);
    acc = helper_28_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1506);
    acc = helper_28_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1507);
    acc = helper_28_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1508);
    acc = helper_28_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1509);
    acc = helper_28_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1510);
    acc = helper_28_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1511);
    acc
}

pub fn helper_28_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(28);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 868)
}

pub fn helper_28_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(29);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 869)
}

pub fn helper_28_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(30);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 870)
}

pub fn helper_28_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(31);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 871)
}

pub fn helper_28_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(32);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 872)
}

pub fn helper_28_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(33);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 873)
}

pub fn helper_28_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(34);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 874)
}

pub fn helper_28_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(35);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 875)
}

pub fn helper_28_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(36);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 876)
}

pub fn helper_28_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(37);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 877)
}

pub fn helper_28_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(38);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 878)
}

pub fn helper_28_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(39);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 879)
}

pub fn helper_28_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(40);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 880)
}

pub fn helper_28_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(41);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 881)
}

pub fn helper_28_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(42);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 882)
}

pub fn helper_28_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(43);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 883)
}

pub fn helper_28_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(44);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 884)
}

pub fn helper_28_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(45);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 885)
}

pub fn helper_28_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(46);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 886)
}

pub fn helper_28_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(47);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 887)
}

pub fn helper_28_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(48);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 888)
}

pub fn helper_28_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(49);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 889)
}

pub fn helper_28_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(50);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 890)
}

pub fn helper_28_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(51);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 891)
}

pub fn helper_28_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(52);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 892)
}

pub fn helper_28_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(53);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 893)
}

pub fn helper_28_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(54);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 894)
}

pub fn helper_28_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(55);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 895)
}

pub fn helper_28_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(56);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 896)
}

pub fn helper_28_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(57);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 897)
}

pub fn helper_28_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(58);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 898)
}

pub fn helper_28_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(59);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 899)
}

pub fn helper_28_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(60);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 900)
}

pub fn helper_28_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(61);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 901)
}

pub fn helper_28_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(62);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 902)
}

pub fn helper_28_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(63);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 903)
}

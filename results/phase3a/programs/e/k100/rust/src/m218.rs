pub fn mix_218(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(235);
    acc = helper_218_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4706);
    acc = helper_218_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4707);
    acc = helper_218_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4708);
    acc = helper_218_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4709);
    acc = helper_218_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4710);
    acc = helper_218_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4711);
    acc = helper_218_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4712);
    acc = helper_218_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4713);
    acc = helper_218_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4714);
    acc = helper_218_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4715);
    acc = helper_218_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4716);
    acc = helper_218_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4717);
    acc = helper_218_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4718);
    acc = helper_218_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4719);
    acc = helper_218_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4720);
    acc = helper_218_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4721);
    acc = helper_218_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4722);
    acc = helper_218_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4723);
    acc = helper_218_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4724);
    acc = helper_218_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4725);
    acc = helper_218_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4726);
    acc = helper_218_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4727);
    acc = helper_218_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4728);
    acc = helper_218_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4729);
    acc = helper_218_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4730);
    acc = helper_218_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4731);
    acc = helper_218_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4732);
    acc = helper_218_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4733);
    acc = helper_218_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4734);
    acc = helper_218_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4735);
    acc = helper_218_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4736);
    acc = helper_218_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4737);
    acc = helper_218_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4738);
    acc = helper_218_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4739);
    acc = helper_218_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4740);
    acc = helper_218_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4741);
    acc
}

pub fn helper_218_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(218);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6758)
}

pub fn helper_218_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(219);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6759)
}

pub fn helper_218_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(220);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6760)
}

pub fn helper_218_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(221);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6761)
}

pub fn helper_218_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(222);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6762)
}

pub fn helper_218_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(223);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6763)
}

pub fn helper_218_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(224);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6764)
}

pub fn helper_218_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(225);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6765)
}

pub fn helper_218_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(226);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6766)
}

pub fn helper_218_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(227);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6767)
}

pub fn helper_218_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(228);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6768)
}

pub fn helper_218_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(229);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6769)
}

pub fn helper_218_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(230);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6770)
}

pub fn helper_218_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(231);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6771)
}

pub fn helper_218_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(232);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6772)
}

pub fn helper_218_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(233);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6773)
}

pub fn helper_218_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(234);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6774)
}

pub fn helper_218_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(235);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6775)
}

pub fn helper_218_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(236);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6776)
}

pub fn helper_218_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(237);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6777)
}

pub fn helper_218_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(238);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6778)
}

pub fn helper_218_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(239);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6779)
}

pub fn helper_218_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(240);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6780)
}

pub fn helper_218_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(241);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6781)
}

pub fn helper_218_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(242);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6782)
}

pub fn helper_218_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(243);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6783)
}

pub fn helper_218_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(244);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6784)
}

pub fn helper_218_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(245);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6785)
}

pub fn helper_218_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(246);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6786)
}

pub fn helper_218_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(247);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6787)
}

pub fn helper_218_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(248);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6788)
}

pub fn helper_218_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(249);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6789)
}

pub fn helper_218_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(250);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6790)
}

pub fn helper_218_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(251);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6791)
}

pub fn helper_218_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(252);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6792)
}

pub fn helper_218_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(253);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6793)
}

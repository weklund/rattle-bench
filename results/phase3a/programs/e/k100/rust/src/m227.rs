pub fn mix_227(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(244);
    acc = helper_227_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4859);
    acc = helper_227_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4860);
    acc = helper_227_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4861);
    acc = helper_227_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4862);
    acc = helper_227_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4863);
    acc = helper_227_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4864);
    acc = helper_227_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4865);
    acc = helper_227_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4866);
    acc = helper_227_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4867);
    acc = helper_227_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4868);
    acc = helper_227_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4869);
    acc = helper_227_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4870);
    acc = helper_227_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4871);
    acc = helper_227_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4872);
    acc = helper_227_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4873);
    acc = helper_227_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4874);
    acc = helper_227_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4875);
    acc = helper_227_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4876);
    acc = helper_227_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4877);
    acc = helper_227_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4878);
    acc = helper_227_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4879);
    acc = helper_227_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4880);
    acc = helper_227_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4881);
    acc = helper_227_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4882);
    acc = helper_227_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4883);
    acc = helper_227_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4884);
    acc = helper_227_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4885);
    acc = helper_227_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4886);
    acc = helper_227_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4887);
    acc = helper_227_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4888);
    acc = helper_227_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4889);
    acc = helper_227_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4890);
    acc = helper_227_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4891);
    acc = helper_227_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4892);
    acc = helper_227_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4893);
    acc = helper_227_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4894);
    acc
}

pub fn helper_227_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(227);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7037)
}

pub fn helper_227_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(228);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7038)
}

pub fn helper_227_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(229);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7039)
}

pub fn helper_227_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(230);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7040)
}

pub fn helper_227_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(231);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7041)
}

pub fn helper_227_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(232);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7042)
}

pub fn helper_227_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(233);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7043)
}

pub fn helper_227_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(234);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7044)
}

pub fn helper_227_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(235);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7045)
}

pub fn helper_227_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(236);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7046)
}

pub fn helper_227_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(237);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7047)
}

pub fn helper_227_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(238);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7048)
}

pub fn helper_227_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(239);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7049)
}

pub fn helper_227_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(240);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7050)
}

pub fn helper_227_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(241);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7051)
}

pub fn helper_227_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(242);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7052)
}

pub fn helper_227_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(243);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7053)
}

pub fn helper_227_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(244);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7054)
}

pub fn helper_227_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(245);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7055)
}

pub fn helper_227_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(246);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7056)
}

pub fn helper_227_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(247);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7057)
}

pub fn helper_227_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(248);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7058)
}

pub fn helper_227_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(249);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7059)
}

pub fn helper_227_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(250);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7060)
}

pub fn helper_227_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(251);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7061)
}

pub fn helper_227_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(252);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7062)
}

pub fn helper_227_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(253);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7063)
}

pub fn helper_227_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(254);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7064)
}

pub fn helper_227_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(255);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7065)
}

pub fn helper_227_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(256);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7066)
}

pub fn helper_227_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(257);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7067)
}

pub fn helper_227_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(258);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7068)
}

pub fn helper_227_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(259);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7069)
}

pub fn helper_227_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(260);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7070)
}

pub fn helper_227_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(261);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7071)
}

pub fn helper_227_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(262);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7072)
}

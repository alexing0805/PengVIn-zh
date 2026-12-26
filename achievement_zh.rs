pub fn text<'a>(id: &str, name: &'a str, desc: &'a str, zh: bool) -> (&'a str, &'a str) {
    if !zh {
        return (name, desc);
    }
    match (id, name) {
        ("1", "Just Like Paradise" | "Achievement #1") => ("如临天堂", "完成任务“钓鱼去”。"),
        ("2", "Paradise Lost" | "Achievement #2") => ("失乐园", "完成第一章。"),
        ("3", "T**s Ass Drug Money" | "Achievement #3") => ("情色、毒品与金钱", "完成第二章。"),
        ("4", "Vice City, Baby!" | "Achievement #4") => ("罪恶都市，宝贝！", "完成第三章。"),
        ("5", "Top Of The World, Ma" | "Achievement #5") => ("妈，我登顶了！", "完成第四章。"),
        ("6", "You Gotta Know When to Get Off" | "Achievement #6") => {
            ("见好就收", "完成最终任务。")
        }
        ("7", "Trust" | "Achievement #7") => ("信任", "完成任务“早餐快跑”。"),
        ("8", "Break the Bank" | "Achievement #8") => ("洗劫一空", "完成任务“毒枭大劫案”。"),
        ("9", "Family Matters" | "Achievement #9") => ("家事要紧", "完成任务“小孩子的把戏”。"),
        ("10", "DWNFALL" | "Achievement #10") => ("跌落神坛", "完成任务“头条人物”。"),
        ("11", "Hi-Jacked" | "Achievement #11") => ("高空劫案", "完成任务“突袭 VCIA”。"),
        ("12", "Snow Storm" | "Achievement #12") => ("暴风雪", "完成任务“野蛮荣耀行动”。"),
        ("13", "A Long Road" | "Achievement #13") => ("漫漫长路", "游戏完成度达到 100%。"),
        ("14", "Cunning Stunts" | "Achievement #14") => ("特技高手", "完成 250 次特技动作。"),
        ("15", "Master of None" | "Achievement #15") => ("样样通，样样松", "每种活动都尝试一次。"),
        ("16", "The Shootist" | "Achievement #16") => ("神枪手", "在所有靶场挑战中获得金牌。"),
        ("17", "Top Fun" | "Achievement #17") => ("乐在空中", "在每个赛点赢得趣味无人机竞速赛。"),
        ("18", "Earn Cash, Not Kudos" | "Achievement #18") => {
            ("要奖金，不要掌声", "赢得 20 场不同的比赛。")
        }
        ("19", "Baited My Tackle" | "Achievement #19") => ("愿者上钩", "在钓鱼挑战中击败卡尔。"),
        ("20", "Stick Fiddler" | "Achievement #20") => ("摇杆高手", "通关一款街机游戏。"),
        ("21", "Road to Rehabilitation" | "Achievement #21") => {
            ("改过自新之路", "完成安迪的最后一个任务。")
        }
        ("22", "This Was No Boat Accident" | "Achievement #22") => {
            ("这可不是海难", "完成肯顿的最后一个任务。")
        }
        ("23", "The Lone Rider" | "Achievement #23") => ("独行骑士", "完成比利的最后一个任务。"),
        ("24", "Strangers & Freaks" | "Achievement #24") => {
            ("陌生人与怪咖", "完成莱奥奈达州 8 条陌生人任务线。")
        }
        ("25", "Supply & Demand" | "Achievement #25") => ("供与求", "完成兰迪的最后一个任务。"),
        ("26", "Spin On This!" | "Achievement #26") => ("转个痛快！", "完成泰隆的最后一个任务。"),
        ("27", "Positive Mental Attitude" | "Achievement #27") => {
            ("积极心态", "在莱奥奈达州所有冥想点冥想。")
        }
        ("28", "Fair Game" | "Achievement #28") => ("合法猎物", "为布雷特猎杀一只独特动物。"),
        ("29", "Don't Touch My Deck" | "Achievement #29") => ("别碰我的牌！", "集齐 3 套收藏卡。"),
        ("30", "You WAiNKer!" | "Achievement #30") => ("WAiNK 狂人！", "在 100 个地点使用 WAiNK。"),
        ("31", "One Last Thing" | "Achievement #31") => ("最后一件事", "完成 50 项挑战。"),
        ("32", "Hot Together" | "Achievement #32") => ("一起惹火上身", "与搭档一起摆脱四星通缉。"),
        ("33", "Retail Therapy" | "Achievement #33") => {
            ("购物疗法", "通缉期间与搭档连抢 3 家商店。")
        }
        ("34", "Whip It Good" | "Achievement #34") => ("香车荟萃", "发现 100 辆载具。"),
        ("35", "Gunslinger" | "Achievement #35") => ("快枪手", "在一次战斗专注中击倒 5 名敌人。"),
        ("36", "Catch Me If You Can" | "Achievement #36") => {
            ("有本事就来抓我", "在 VCIA 来一次计划外的起飞。")
        }
        ("37", "Challenging Tank" | "Achievement #37") => {
            ("坦克大挑战", "“犀牛”坦克里还真有点热。")
        }
        ("38", "Sneakthief" | "Achievement #38") => ("神偷", "神不知鬼不觉地抢劫一家珠宝店。"),
        ("39", "Maximum Withdrawal" | "Achievement #39") => {
            ("大额取款", "抢劫 5 座银行金库并成功脱身。")
        }
        ("40", "A Classic Blitz Play" | "Achievement #40") => {
            ("经典闪电突袭", "抢劫一辆运钞车并成功脱身。")
        }
        ("41", "The Goodtime State" | "Achievement #41") => ("欢乐之州", "探索整个莱奥奈达州。"),
        ("42", "Pest Control" | "Achievement #42") => ("除害专家", "抢劫每个帮派的一处非法生意。"),
        ("43", "In The Beginning…" | "Achievement #43") => {
            ("梦开始的地方…", "在海洋海滩一边赏景一边喝鸡尾酒。")
        }
        ("44", "Capital Offense" | "Achievement #44") => ("罪行重大", "用经典方式撞出汽车展厅。"),
        ("45", "Let’s Go Bowling" | "Achievement #45") => {
            ("去打保龄球吧", "在科尔特保龄球馆完成挥臂。")
        }
        ("46", "Personal Best" | "Achievement #46") => ("个人最佳", "一对人气爆棚的搭档。"),
        ("47", "Actions Speak Louder" | "Achievement #47") => {
            ("行动胜于言语", "无论好坏，选择已做出。")
        }
        ("48", "Bad Luck, I Guess" | "Achievement #48") => ("可能只是运气差", "第二次就灵了。"),
        ("49", "The Truth Is Out There" | "Achievement #49") => {
            ("真相就在外面", "刚才到底发生了什么？")
        }
        ("50", "Ten Pin" | "Achievement #50") => ("全中！", "驾车经过时用近战攻击把他们击倒。"),
        ("51", "Dime on the Dollar" | "Achievement #51") => {
            ("十里抽一", "找联系人洗标记钞票赚 25 万美元。")
        }
        ("52", "Treat Yo Self" | "Achievement #52") => {
            ("犒劳自己", "在各类商店累计消费 10 万美元。")
        }
        ("53", "Little Boxes" | "Achievement #53") => ("小小方盒", "买下所有车库房产。"),
        ("54", "On the Spot" | "Achievement #54") => {
            ("当场登记", "在 Scooter Bros 登记 10 辆载具。")
        }
        ("1000", "Vice Got a Price!" | "Achievement #1000") => {
            ("罪恶有价！", "恭喜你成为莱奥奈达传奇！")
        }
        _ => (name, desc),
    }
}

// Our own explanations of Navya-Nyāya-Bhāṣā-Pradīpa, Texts 1-53, as presented in Ujjwala
// Jha's Primer. They cite the book and do not copy its translation or notes.
// "Try this" is code.replace(tryFind, tryReplace), and must trigger expectRule
// or show expectPicture. Line numbers in a hint are those of the starting code.
// A lesson whose starting code shows a hint on purpose lists it in startRules.

/** The learner's code with the lesson's change made, or null if the part it changes is gone. */
export function applyChange(lesson, code) {
  return code.includes(lesson.tryFind) ? code.replace(lesson.tryFind, lesson.tryReplace) : null;
}

export const lessons = [
  {
    id: 1,
    title: "Whatever is located is a property",
    source: "Text 1, pp. 21-25",
    text: `
      <p>Start with one shape: something resides in something else. Whatever resides is
      called a property (<em>dharma</em>), and the thing it resides in is its locus.</p>
      <p>This is wider than the everyday word. Water in a pot is a property of the pot, and
      cloth is a property of the threads that make it up.</p>
      <p>A few things reside nowhere in particular. Ether is the book's example, and it is
      called unlocated.</p>
      <p>Each line of code below either names some things or says what resides where.
      You can also say how, as in <code>by contact</code>. Lesson 8 explains the choices.</p>`,
    code: `# Name the things first
substance water, pot, cloth, threads
unlocated ether

# Then say what resides where
water in pot by contact
cloth in threads
`,
    tryText: "Say that ether resides in the pot.",
    hint: "Add a new line after line 7: <code>ether in pot</code>. Then look at line 3 and ask what <code>unlocated</code> says about ether.",
    tryFind: "cloth in threads\n",
    tryReplace: "cloth in threads\nether in pot\n",
    expectRule: "R4",
  },
  {
    id: 2,
    title: "One universal in many individuals",
    source: "Text 2, pp. 26-27",
    text: `
      <p>People differ in looks, character and birthplace, yet we call every one of them
      human. The book explains this with a universal (<em>jāti</em>): one humanhood, present
      in each person, puts them all in the same class.</p>
      <p>A property that is not a universal is called extraneous (<em>upādhi</em>). The next
      two lessons cover its two kinds.</p>
      <p>The code places the same humanhood in two people. The <code>cognition</code> block
      describes what you know when you think “a human being” about one of them.</p>`,
    code: `substance devadatta, maitri
universal humanhood

# The same humanhood is in both
humanhood in devadatta
humanhood in maitri

cognition "a human being":
    qualificand: devadatta
    qualifier: humanhood
    relation: inherence
`,
    tryText: "Remove the line that declares humanhood. Nothing can be said about it until it is named.",
    hint: "Delete line 2, <code>universal humanhood</code>. Humanhood is still used in three places below, so expect the same message for each of them.",
    tryFind: "universal humanhood\n",
    tryReplace: "",
    expectRule: "R1",
  },
  {
    id: 3,
    title: "A property you can take apart",
    source: "Text 3, p. 28",
    text: `
      <p>Some extraneous properties can be explained by listing what they consist of. The
      book's example is beasthood: to be a beast is to have bristles, a tail and so on.</p>
      <p>Because it breaks down into parts, beasthood is a divisible property
      (<em>sakhaṇḍopādhi</em>) and not a universal.</p>
      <p>The book has a second example, colour (<em>rūpa</em>). Its two parts are a universal,
      colourness, and the locus of that universal. In this language a name has only one kind, so
      later lessons declare colour as a quality.</p>
      <p>In code, a divisible property names its parts after <code>has</code>, and each part
      must be declared first. This lesson has no cognition, so there is no picture.</p>`,
    code: `substance bristle, tail

# To be a beast is to have these
divisible beasthood has bristle, tail
`,
    tryText: "Remove the parts from beasthood. A divisible property without parts makes no sense.",
    hint: "On line 4, delete everything after <code>divisible beasthood</code>. The message tells you what a divisible property needs.",
    tryFind: " has bristle, tail",
    tryReplace: "",
    expectRule: "syntax",
  },
  {
    id: 4,
    title: "A property you cannot take apart",
    source: "Text 4, p. 29, with an example from Text 6, p. 30",
    text: `
      <p>Other extraneous properties have no parts at all. The book's example is
      positiveness, the property of being something present and not an absence.</p>
      <p>Try to define it and you can only set it against absence. You cannot list what it
      is made of, as you can with beasthood.</p>
      <p>Such a property is called indivisible (<em>akhaṇḍopādhi</em>). The picture shows it
      qualifying a cloth, as in the thought “a cloth is positive”. The relation used here,
      self-linking, is the subject of the next lesson.</p>`,
    code: `substance cloth, part
indivisible positiveness

positiveness in cloth

cognition "a cloth is positive":
    qualificand: cloth
    qualifier: positiveness
    relation: self_linking
`,
    tryText: "Give positiveness a part.",
    hint: "On line 2, copy the pattern of a divisible property: add <code>has part</code> at the end. Then compare the word <code>indivisible</code> with what you added.",
    tryFind: "indivisible positiveness\n",
    tryReplace: "indivisible positiveness has part\n",
    expectRule: "syntax",
  },
  {
    id: 5,
    title: "How each one resides",
    source: "Text 5, pp. 29-30",
    text: `
      <p>Universals and indivisible properties both lack parts, so what separates them? The
      book's answer is the relation by which each resides in its locus.</p>
      <p>A universal always resides by inherence (<em>samavāya</em>). An indivisible property
      links itself to its locus, with nothing else in between. That relation is called
      self-linking (<em>svarūpa</em>).</p>
      <p>The compiler enforces both rules. If you leave out <code>by</code>, it fills in the
      right relation for these two kinds.</p>`,
    code: `substance pot
universal potness
indivisible positiveness

potness in pot by inherence
positiveness in pot by self_linking

cognition "a pot":
    qualificand: pot
    qualifier: potness
    relation: inherence
`,
    tryText: "Make potness reside in the pot by contact.",
    hint: "On line 5, change the word after <code>by</code> to <code>contact</code>. Contact joins two substances. Is potness a substance?",
    tryFind: "potness in pot by inherence",
    tryReplace: "potness in pot by contact",
    expectRule: "R2",
  },
  {
    id: 6,
    title: "Where qualifiers stop",
    source: "Text 6, pp. 30-33",
    text: `
      <p>To know something as a pot, you must first know potness, its qualifier
      (<em>prakāra</em>). Must you then know the qualifier of potness, and so on forever?</p>
      <p>The book stops the regress. A universal or an indivisible property that is not put
      into words is known directly. Everything else is known through a qualifier.</p>
      <p>Men and sticks are not exceptions, so the code writes <code>man as manhood</code>
      and <code>stick as stickness</code>. The last block puts potness itself into words, so potness now needs a qualifier. The book
      does not say what kind of property potness-ness is. Calling it indivisible is our
      choice.</p>`,
    code: `substance pot, man, stick
universal potness, manhood, stickness
indivisible potnessness

potness in pot
manhood in man
stickness in stick
stick in man by contact
potnessness in potness

cognition "a pot":
    qualificand: pot
    qualifier: potness
    relation: inherence

cognition "a man with a stick":
    qualificand: man as manhood
    qualifier: stick as stickness
    relation: contact

cognition "potness":
    qualificand: potness
    qualifier: potnessness
    relation: self_linking
`,
    tryText: "Remove “as stickness” and read the hint.",
    hint: "On line 18, leave only <code>qualifier: stick</code>. A stick is a substance, so the cognition must say what it is known through. A universal, as on line 13, can stop there.",
    tryFind: "stick as stickness",
    tryReplace: "stick",
    expectRule: "R7",
  },
  {
    id: 7,
    title: "A relation makes one thing qualify another",
    source: "Text 7, pp. 33-34",
    text: `
      <p>Put a stick in the corner and a man across the room. You see a stick and you see a
      man, but you do not see a man with a stick.</p>
      <p>When he picks it up, contact (<em>saṃyoga</em>) joins the two. The stick becomes the
      qualifier and the man becomes the thing qualified, the qualificand
      (<em>viśeṣya</em>).</p>
      <p>The compiler follows this closely. A cognition may use a relation only if the
      program has already said that the relation holds.</p>`,
    code: `substance man, stick
universal manhood, stickness

manhood in man
stickness in stick

# He is holding it
stick in man by contact

cognition "a man with a stick":
    qualificand: man as manhood
    qualifier: stick as stickness
    relation: contact
`,
    tryText: "Take the stick out of his hand by removing the contact line.",
    hint: "Delete line 8, <code>stick in man by contact</code>. The cognition below still says the man has the stick, and nothing supports that any more.",
    tryFind: "stick in man by contact\n",
    tryReplace: "",
    expectRule: "R6",
  },
  {
    id: 8,
    title: "Three direct relations",
    source: "Text 8, pp. 35-39",
    text: `
      <p>A direct relation (<em>sākṣāt-sambandha</em>) has no other relation inside it. The
      book says there are many kinds and names three here. What you are joining decides which
      one fits.</p>
      <p>Inherence joins things never found apart, such as a quality and its substance, or a
      whole and its parts. Contact joins two substances, and it can end: pour the water out
      and it is gone.</p>
      <p>When a house has no cloth in it, the absence of cloth is in the house. An absence
      cannot touch anything or inhere in it, so it links itself, by self-linking.</p>
      <p>Line 8 shows a hint, not an error. The compiler cannot see that threads make up the
      cloth, so it tells you what the line claims.</p>`,
    code: `substance man, water, vessel
substance cloth, threads, house
quality colour

# Inherence: a quality in a substance
colour in man by inherence
# Inherence: a whole in its parts
cloth in threads by inherence
# Contact: one substance and another
water in vessel by contact
# Self-linking: an absence in its locus
absence of cloth in house by self_linking

cognition "there is no cloth in the house":
    qualificand: house
    qualifier: absence of cloth
    relation: self_linking
`,
    startRules: ["R9"],
    tryText: "Say that colour touches the man: change its relation to contact.",
    hint: "On line 6, change <code>inherence</code> to <code>contact</code>. Colour is a quality, and contact needs a substance at both ends. The hint about cloth and threads was there before your change.",
    tryFind: "colour in man by inherence",
    tryReplace: "colour in man by contact",
    expectRule: "R8",
  },
  {
    id: 9,
    title: "Inherence lasts",
    source: "Text 9, pp. 39-40",
    text: `
      <p>The book's sentence is “the handsome brahmin walks”. It places three things in one
      person: a universal (brahminhood), a quality (handsomeness) and an action (walking). All
      three reside in him by inherence.</p>
      <p>Inherence is called eternal (<em>nitya</em>), in a limited sense: it lasts as long as
      either of the two things exists. For that reason it is also named
      <em>ayuta-sambandha</em>, the relation of things that cannot be separated.</p>
      <p>Compare the man and his stick. Both can go on existing after he puts it down, and only
      the contact ends.</p>
      <p>The language does not record time, so the compiler checks what inherence joins and not
      how long it lasts.</p>`,
    code: `substance brahmin
universal brahminhood
quality handsomeness
action walking

# "The handsome brahmin walks"
brahminhood in brahmin by inherence
handsomeness in brahmin by inherence
walking in brahmin by inherence

cognition "a brahmin":
    qualificand: brahmin
    qualifier: brahminhood
    relation: inherence
`,
    tryText: "Make walking reside in him by self-linking.",
    hint: "On line 9, change <code>inherence</code> to <code>self_linking</code>. Look at line 4 to see what kind of thing walking is, then at how lines 7 and 8 place the other two.",
    tryFind: "walking in brahmin by inherence",
    tryReplace: "walking in brahmin by self_linking",
    expectRule: "R10",
  },
  {
    id: 10,
    title: "Contact begins and ends, absence links itself",
    source: "Text 10, pp. 40-42",
    text: `
      <p>Contact is not a separate category of thing. The book counts it among the qualities.
      It starts when at least one of two substances moves, as when a hand touches a table, and
      movement ends it again.</p>
      <p>Now hear the sentence “there is no cloth on the ground”. You understand that an
      absence of cloth is on the ground. By which relation?</p>
      <p>An absence is not a substance, so it cannot be in contact. It is not a positive thing
      either, so it cannot inhere. Only self-linking is left. The book gives this relation a
      second name, <em>viśeṣaṇatā</em>, which means being a qualifier.</p>
      <p>In code, <code>in</code> covers both “in” and “on”.</p>`,
    code: `substance hand, table, cloth, ground

# The hand touches the table
hand in table by contact

# There is no cloth on the ground
absence of cloth in ground by self_linking

cognition "there is no cloth on the ground":
    qualificand: ground
    qualifier: absence of cloth
    relation: self_linking
`,
    tryText: "Say that the absence of cloth touches the ground.",
    hint: "On line 7, change <code>self_linking</code> to <code>contact</code>. Contact joins two substances. Which side of this line is not a substance?",
    tryFind: "absence of cloth in ground by self_linking",
    tryReplace: "absence of cloth in ground by contact",
    expectRule: "R8",
  },
  {
    id: 11,
    title: "Relations made of relations",
    source: "Text 11, pp. 43-45",
    text: `
      <p>A man holding a stick is in the house. The stick is related to the house too, by way of
      the man. A relation built from other relations like this is called indirect
      (<em>paramparā-sambandha</em>).</p>
      <p>Write <code>with</code> for the two ends and <code>through</code> for the thing in
      between. Each step must already be stated as a direct relation. Lesson 17 explains why it
      is <code>with</code> and not <code>in</code>.</p>
      <p>The steps can also meet in the middle. The colour of the threads is in the threads, and
      so is the cloth, as a whole in its parts. The colour is therefore related to the cloth by way of
      the threads. The book also calls this co-locatedness
      (<em>sāmānādhikaraṇya</em>).</p>
      <p>In the picture, the dotted line is the indirect relation. The hint on line 13 is the
      one you met in lesson 8.</p>`,
    code: `substance stick, man, house, cloth, threads
quality thread_colour
universal stickness
stickness in stick by inherence

# The stick and the house, by way of the man
stick in man by contact
man in house by contact
stick with house through man

# The threads' colour and the cloth
thread_colour in threads by inherence
cloth in threads by inherence
thread_colour with cloth through threads

cognition "a house with a stick":
    qualificand: house
    qualifier: stick as stickness
    relation: through man
`,
    startRules: ["R9"],
    tryText: "Remove the line that puts the threads' colour in the threads.",
    hint: "Delete line 12, <code>thread_colour in threads by inherence</code>. The indirect relation two lines below it was made of two direct ones, and you have removed one of them.",
    tryFind: "thread_colour in threads by inherence\n",
    tryReplace: "",
    expectRule: "R11",
  },
  {
    id: 12,
    title: "Chains of any length",
    source: "Text 12, pp. 45-47",
    text: `
      <p>Direct relations are limited in number, and each joins certain kinds of things. Indirect
      relations have no such limit. You can put as many things in between as you like, and
      distance does not matter.</p>
      <p>The shortest chain has two direct relations and three things. The one below has three
      relations and four things.</p>
      <p>The book's own example is political. The people of India are in England by way of the
      ruler that both countries had. You cannot write that one yet, because
      this language has no relation for ruling.</p>
      <p>Your code can only use steps it has stated. Take one away and the chain breaks.</p>`,
    code: `substance shirt, man, house
quality blue

# Three direct relations
blue in shirt by inherence
shirt in man by contact
man in house by contact

# One indirect relation made of all three
blue with house through shirt, man
`,
    tryText: "Remove the first step, blue in the shirt.",
    hint: "Delete line 5, <code>blue in shirt by inherence</code>. Then follow the chain on the last line from <code>blue</code> to <code>house</code> and find the step that is missing.",
    tryFind: "blue in shirt by inherence\n",
    tryReplace: "",
    expectRule: "R11",
  },
  {
    id: 13,
    title: "Where a chain begins and ends",
    source: "Text 13, pp. 47-48",
    text: `
      <p>The names of indirect relations use the word “itself” (<em>sva</em>), as in “being
      connected with what is connected with itself”. The book has a rule about that
      word, and calls it the deep secret of indirect relations.</p>
      <p>“Itself” is the thing the chain begins from. By that relation, it resides in whatever the
      chain ends at. Here the chain begins from the stick and ends at the house.</p>
      <p>Begin from the house instead and you make a different claim, even though the man is
      still in between. You have to state it separately.</p>`,
    code: `substance stick, man, house
universal stickness, houseness
stickness in stick by inherence
houseness in house by inherence

stick in man by contact
man in house by contact

# Begins from the stick, ends at the house
stick with house through man

cognition "from the stick to the house":
    qualificand: house
    qualifier: stick as stickness
    relation: through man
`,
    tryText: "Swap the two ends in the cognition, so that the chain begins from the house.",
    hint: "Swap the two things: change line 13 to <code>qualificand: stick</code> and the line below it to <code>qualifier: house as houseness</code>. The chain on line 10 begins from the stick. Does any chain begin from the house?",
    tryFind: "qualificand: house\n    qualifier: stick as stickness",
    tryReplace: "qualificand: stick\n    qualifier: house as houseness",
    expectRule: "R6",
  },
  {
    id: 14,
    title: "Placing and only connecting",
    source: "Text 14, pp. 48-50",
    text: `
      <p>Some relations put one thing in or on another, like a pot on the ground. The pot is
      located (<em>ādheya</em>) and the ground is its locus (<em>ādhāra</em>). The book calls
      such a relation occurrence-exacting (<em>vṛtti-niyāmaka</em>). Others only connect two
      things.</p>
      <p>In code, <code>in</code> places and <code>with</code> only connects.</p>
      <p>“There is a pot on the ground” and “the ground has a pot” describe the same reality.
      The first is about the pot and the second is about the ground. The cognition below is the
      second one, so the ground is its qualificand.</p>`,
    code: `substance pot, cloth, ground
universal potness
potness in pot by inherence

# Both of these place something on the ground
pot in ground by contact
absence of cloth in ground by self_linking

cognition "the ground has a pot":
    qualificand: ground
    qualifier: pot as potness
    relation: contact
`,
    tryText: "Write the absence of cloth using with, as if it were only connected to the ground.",
    hint: "On line 7, change <code>in</code> to <code>with</code>. Use <code>in</code> when one thing sits in the other, and <code>with</code> when they are only connected. Which does self-linking do?",
    tryFind: "absence of cloth in ground",
    tryReplace: "absence of cloth with ground",
    expectRule: "R12",
  },
  {
    id: 15,
    title: "Hand on hand, hand against hand",
    source: "Text 15, pp. 50-51",
    text: `
      <p>Inherence always places one thing in another. Contact is different, because it can do
      either.</p>
      <p>Lay one hand on top of the other. The upper hand is on the lower one, so this contact
      places it. Now press your palms together in greeting. The hands still touch, but neither
      is on the other. This contact only connects them.</p>
      <p>The picture shows the pressed palms side by side. In code you choose between
      <code>in</code> and <code>with</code>, because the compiler cannot see your hands.</p>`,
    code: `substance left_hand, right_hand
universal handness
quality warmth
handness in left_hand by inherence

# Palms pressed together
left_hand with right_hand by contact
# A quality is always in its substance
warmth in left_hand by inherence

cognition "palms pressed together":
    qualificand: right_hand
    qualifier: left_hand as handness
    relation: contact
`,
    tryText: "Say that warmth is only connected with the left hand.",
    hint: "On line 9, change <code>in</code> to <code>with</code>. Contact can go either way, as line 7 shows. Ask whether inherence can.",
    tryFind: "warmth in left_hand",
    tryReplace: "warmth with left_hand",
    expectRule: "R12",
  },
  {
    id: 16,
    title: "The king's minister",
    source: "Text 16, pp. 51-54",
    text: `
      <p>A king has a minister. The two are related as owner and owned
      (<em>sva-svāmi-bhāva</em>), but nobody would say that the minister is in the king. You
      say “the king's minister”.</p>
      <p>Wealth works the same way. If it belongs to Caitra, he is its owner and not its
      place.</p>
      <p>Write the owned thing first and its owner second, joined by <code>with</code>. The
      order matters here, because it says who owns whom.</p>`,
    code: `substance king, minister
universal kingness
kingness in king by inherence

# The owned thing comes first
minister with king by ownedness

cognition "the king's minister":
    qualificand: minister
    qualifier: king as kingness
    relation: ownedness
`,
    tryText: "Put the minister in the king.",
    hint: "On line 6, change <code>with</code> to <code>in</code>. Line 6 says who owns whom. Does owning put the minister inside the king?",
    tryFind: "minister with king",
    tryReplace: "minister in king",
    expectRule: "R13",
  },
  {
    id: 17,
    title: "Indirect relations rarely place",
    source: "Text 17, pp. 54-55",
    text: `
      <p>A man with a tuft of hair is in the house. Nobody says that the house has a tuft. The
      tuft is related to the house by way of the man, and that is all.</p>
      <p>The book says almost all indirect relations are like this: they connect two things and
      do not place one in the other. That is why these lessons write them using
      <code>with</code>.</p>
      <p>You can still write <code>in</code>, because the book says “almost all” and not “all”.
      The compiler then shows a hint, so you can check that you mean it.</p>`,
    code: `substance tuft, man, house

tuft in man by contact
man in house by contact

tuft with house through man
`,
    tryText: "Say that the tuft is in the house.",
    hint: "On line 6, change <code>with</code> to <code>in</code>. The tuft is in the man and the man is in the house, but the relation from tuft to house is indirect.",
    tryFind: "tuft with house",
    tryReplace: "tuft in house",
    expectRule: "R14",
  },
  {
    id: 18,
    title: "Everything is in Time",
    source: "Text 18, pp. 55-57",
    text: `
      <p>Time (<em>kāla</em>) is one, without beginning or end, and everything is in it. The
      relation is called temporal (<em>kālika</em>). We cut Time into days and years for our
      own convenience.</p>
      <p>You do not need to name <code>time</code>, because there is only one.</p>
      <p>The temporal relation can also hold between two ordinary things. It then says that they
      exist at the same time, so they are contemporaries. Neither is in the other, so write
      <code>with</code>.</p>`,
    code: `substance pot, king, minister
universal potness
potness in pot by inherence

pot in time by temporal
king with minister by temporal

cognition "a pot in time":
    qualificand: time
    qualifier: pot as potness
    relation: temporal
`,
    tryText: "Say that the king is in the minister by the temporal relation.",
    hint: "On line 6, change <code>with</code> to <code>in</code>. Compare line 5, where the locus is <code>time</code> itself. The king and the minister only share a time.",
    tryFind: "king with minister",
    tryReplace: "king in minister",
    expectRule: "R17",
  },
  {
    id: 19,
    title: "This one is not two",
    source: "Text 19, pp. 57-59",
    text: `
      <p>Here are two pots. Point at one of them and you can say “this is not two”. You can also
      say “this has the number two”, because the number is in each pot as well. Both are
      true, because two different relations are involved.</p>
      <p>By inherence, the number two is in
      each pot. By <em>paryāpti</em>, which we write as <code>saturation</code>, it is in both
      pots together and in neither one alone.</p>
      <p>State the inherence in each pot first. What is in several things together must also be in
      each of them.</p>`,
    code: `substance pot1, pot2
quality duality
universal dualityness
dualityness in duality by inherence

# In each pot
duality in pot1 by inherence
duality in pot2 by inherence
# In both pots together
duality in pot1, pot2 by saturation

cognition "two pots":
    qualificand: pot1, pot2
    qualifier: duality as dualityness
    relation: saturation
`,
    tryText: "Remove the line that puts the number two in the second pot.",
    hint: "Delete line 8, <code>duality in pot2 by inherence</code>. Line 10 puts the number in both pots together, so each pot must also have it on its own.",
    tryFind: "duality in pot2 by inherence\n",
    tryReplace: "",
    expectRule: "R16",
  },
  {
    id: 20,
    title: "Many causes, one effect",
    source: "Text 20, pp. 60-61",
    text: `
      <p>A potter, clay and a stick are all causes of a pot. Each has the property of being a
      cause, which we call <em>causeness</em>. In the potter it is limited by potterness, and in
      the clay by clayness. What limits a property in this way is its <em>delimitor</em>
      (<em>avacchedaka</em>).</p>
      <p>Being a delimitor is itself a property. It is in each delimitor by self-linking, and in
      all of them together by saturation, as the number two is in two pots.</p>
      <p>In the picture, a double arrow comes from each delimitor. A two-headed arrow joins two
      properties that describe each other.</p>`,
    code: `substance pot, potter, clay, stick
universal potness, potterness, clayness, stickness
potness in pot by inherence
potterness in potter by inherence
clayness in clay by inherence
stickness in stick by inherence

causation "a pot is made":
    cause: potter
    cause: clay
    cause: stick
    effect: pot
`,
    tryText: "Say that the clay makes itself.",
    hint: "On line 12, change <code>pot</code> to <code>clay</code>. Then compare it with the causes listed above it.",
    tryFind: "effect: pot",
    tryReplace: "effect: clay",
    expectRule: "R5",
    noFix: true,
  },
  {
    id: 21,
    title: "A desire is of something",
    source: "Text 21, pp. 61-64",
    text: `
      <p>You cannot want without wanting something. What a desire or a cognition is of is its
      <em>content</em> (<em>viṣaya</em>). Declare such things with <code>contentful</code>.</p>
      <p>A relation is named after what is in the thing it ends in. From the pot to the desire,
      the relation is <code>containerness</code> (<em>viṣayitā</em>). From the desire to the pot,
      it is <code>contentness</code> (<em>viṣayatā</em>).</p>
      <p>Neither thing is really in the other, so write <code>with</code>.</p>`,
    code: `substance pot
universal potness
potness in pot by inherence
contentful desire

pot with desire by containerness
desire with pot by contentness

cognition "a desire for a pot":
    qualificand: desire
    qualifier: pot as potness
    relation: containerness
`,
    tryText: "Name the relation from the pot to the desire after the wrong end.",
    hint: "On line 6, change <code>containerness</code> to <code>contentness</code>. The relation is named after the end it leads to: the desire contains, and the pot is its content.",
    tryFind: "pot with desire by containerness",
    tryReplace: "pot with desire by contentness",
    expectRule: "R18",
  },
  {
    id: 22,
    title: "The berry is in the vessel",
    source: "Text 22, pp. 64-66",
    text: `
      <p>When a berry is in a vessel, the two touch each other. Still, the berry is in the vessel
      and the vessel is not in the berry. Every relation has a direction. It starts from one
      thing and ends in the other.</p>
      <p>The same holds for a property and the thing that has it. The property is in the thing,
      and the thing is not in the property.</p>`,
    code: `substance berry, vessel
universal berryness
berryness in berry by inherence

berry in vessel by contact

cognition "the vessel has a berry":
    qualificand: vessel
    qualifier: berry as berryness
    relation: contact
`,
    tryText: "Say that the vessel is in the berry as well.",
    hint: "Add a new line after line 5: <code>vessel in berry by contact</code>. Read the two lines together and ask whether both can be true.",
    tryFind: "berry in vessel by contact\n",
    tryReplace: "berry in vessel by contact\nvessel in berry by contact\n",
    expectRule: "R19",
  },
  {
    id: 23,
    title: "Being located, and being a locus",
    source: "Text 23, pp. 66-70",
    text: `
      <p>While the berry is in the vessel, each has a property that it owes to the other. The
      berry has <em>locatedness</em> (<em>ādheyatā</em>), and the vessel has <em>locusness</em>
      (<em>ādhāratā</em>).</p>
      <p>Take the berry out and the vessel is still a vessel, but it is no longer a locus.
      Vesselness is in the vessel for as long as the vessel lasts. Locatedness and locusness come
      and go with the other thing.</p>
      <p>The book does not say here by which relation the two properties are in their things.
      Writing self-linking is our choice.</p>`,
    code: `substance berry, vessel, ground
berry in vessel by contact

cognition "the berry is located in the vessel":
    qualificand: berry
    qualifier: locatedness described by vessel
    relation: self_linking

cognition "the vessel is the locus of the berry":
    qualificand: vessel
    qualifier: locusness described by berry
    relation: self_linking
`,
    tryText: "Take the berry out of the vessel in the second cognition, and speak of the ground.",
    hint: "On line 10, change <code>vessel</code> to <code>ground</code>. The next line calls it a locus of the berry. Look at line 2 to see where the berry is.",
    tryFind: "qualificand: vessel",
    tryReplace: "qualificand: ground",
    expectRule: "R20",
    noFix: true,
  },
  {
    id: 24,
    title: "Short form and full form",
    source: "Text 24, pp. 70-72",
    text: `
      <p>Locatedness and locusness describe each other. There are two ways to say so. The short
      form says that the berry’s locatedness is described by the vessel. The full form says that
      it is described by the locusness in the vessel.</p>
      <p>Both forms mean the same. The full form shows that a property is described by the
      property that is its partner.</p>`,
    code: `substance berry, vessel
berry in vessel by contact

cognition "short form":
    qualificand: berry
    qualifier: locatedness described by vessel
    relation: self_linking

cognition "full form":
    qualificand: berry
    qualifier: locatedness described by locusness in vessel
    relation: self_linking
`,
    tryText: "Describe locatedness by another locatedness.",
    hint: "On line 11, change <code>locusness</code> to <code>locatedness</code>. The berry's locatedness is described by its partner in the vessel, so ask what the partner of locatedness is.",
    tryFind: "described by locusness in",
    tryReplace: "described by locatedness in",
    expectRule: "R20",
    noFix: true,
  },
  {
    id: 25,
    title: "An absence is always of something",
    source: "Text 25, pp. 72-75",
    text: `
      <p>There is no colour in air. This absence has two ends. Colour, which is absent, is its
      <em>counter-positive</em> (<em>pratiyogin</em>). Air, where it is absent, is its
      <em>base-relatum</em> (<em>anuyogin</em>).</p>
      <p>Write an absence with <code>no</code>, and say by which relation the thing is absent.
      Where a thing is absent, the thing itself is not.</p>
      <p>Similarity is like absence in one way. It too is always similarity to something, as when
      a face has <code>similarity of moon</code>.</p>`,
    code: `substance air, face, moon
quality colour
universal colourness
colourness in colour by inherence

no colour in air by inherence
similarity of moon in face by self_linking

cognition "air has no colour":
    qualificand: air
    qualifier: absence of colour by inherence
    relation: self_linking
`,
    tryText: "Say that air has colour too.",
    hint: "Add a new line after line 6: <code>colour in air by inherence</code>. It names the same thing, the same place and the same relation as line 6.",
    tryFind: "no colour in air by inherence\n",
    tryReplace: "no colour in air by inherence\ncolour in air by inherence\n",
    expectRule: "R21",
    noFix: true,
  },
  {
    id: 26,
    title: "Present in one form, absent in another",
    source: "Text 26, pp. 75-78",
    text: `
      <p>A white cloth is in the house. Three things can still be absent there.</p>
      <ul>
        <li>The cloth, by another relation. It is there by contact and not by inherence.</li>
        <li>A blue cloth. The cloth that is there is white.</li>
        <li>A cloth and a pot, both together. The pot is missing, so the two are not both
        there.</li>
      </ul>
      <p>Write the form of the absent thing after <code>as</code>.</p>`,
    code: `substance cloth, pot, house
quality blue, white
universal clothness
clothness in cloth by inherence
white in cloth by inherence

cloth in house by contact
no cloth in house by inherence
no cloth as blue in house by contact
no cloth, pot in house by contact
`,
    tryText: "Say that a white cloth is absent.",
    hint: "On line 9, change <code>blue</code> to <code>white</code>. Then look at line 5 for the colour of the cloth, and at line 7 for where the cloth is.",
    tryFind: "no cloth as blue",
    tryReplace: "no cloth as white",
    expectRule: "R21",
    noFix: true,
  },
  {
    id: 27,
    title: "Two things limit an absence",
    source: "Text 27, pp. 78-85",
    text: `
      <p>Being absent gives the pot a property, <em>counter-positiveness</em>
      (<em>pratiyogitā</em>). It comes to the pot only through the absence. Potness is the pot’s
      own, and it limits this acquired property.</p>
      <p>The relation limits it too. “No pot, by contact” is a different absence from “no pot, by
      inherence”.</p>
      <p>In the picture, follow the double arrow from potness.</p>`,
    code: `substance pot, ground
universal potness
potness in pot by inherence

no pot in ground by contact
`,
    tryText: "Deny another relation and watch the picture.",
    hint: "On line 5, change <code>contact</code> to <code>inherence</code>. There is no error this time. In the picture, find the two things that limit the absence and see which one changed.",
    tryFind: "in ground by contact",
    tryReplace: "in ground by inherence",
    expectPicture: "by potness and by the relation of inherence",
  },
  {
    id: 28,
    title: "Always say which relation",
    source: "Text 28, pp. 85-88",
    text: `
      <p>By the temporal relation, everything is everywhere, since all things are in Time. If you
      only say “there is no pot here”, someone can answer that the pot is here by that
      relation.</p>
      <p>So an absence must name the relation it denies. The language asks for it whenever you
      write <code>no</code>.</p>`,
    code: `substance pot, ground
universal potness
potness in pot by inherence

pot in time by temporal
no pot in ground by contact
`,
    tryText: "Say that the pot is absent by the temporal relation.",
    hint: "On line 6, change <code>contact</code> to <code>temporal</code>. Line 5 shows how a pot is in time. Ask whether anything can be absent in that way.",
    tryFind: "no pot in ground by contact",
    tryReplace: "no pot in ground by temporal",
    expectRule: "R23",
    noFix: true,
  },
  {
    id: 29,
    title: "Neither less nor more",
    source: "Text 29, pp. 88-91",
    text: `
      <p>Many properties are in a pot, such as its colour and its being a substance. Which one
      limits its counter-positiveness? The one that is in every pot and in nothing else. A
      property found in fewer things, or in more, would not fit.</p>
      <p>The full reading of “there is no pot on the ground” is under the picture. It names what
      is absent, where, in what form and by which relation.</p>`,
    code: `substance pot, ground
quality blue
universal potness, groundness
potness in pot by inherence
groundness in ground by inherence
blue in pot by inherence

no pot in ground by contact
`,
    tryText: "Deny only a blue pot. The delimitor changes.",
    hint: "On line 8, write <code>no pot as blue in ground by contact</code>. There is no error. In the picture, the delimitor changes from potness to blue.",
    tryFind: "no pot in",
    tryReplace: "no pot as blue in",
    expectPicture: "delimited by blue and by the relation of contact",
  },
  {
    id: 30,
    title: "How to name a delimitor",
    source: "Text 30, pp. 92-93",
    text: `
      <p>There is a rule for finding the delimitor. Take the word for the absent thing and add
      “-ness” or “-hood”, as Sanskrit adds <em>-tva</em> or <em>-tā</em>. For a pot it is
      potness.</p>
      <p>If the program states a universal such as potness, the language uses it. If not, it
      follows this rule and writes the word with a hyphen, as in “cloth-ness”.</p>`,
    code: `substance pot, cloth, ground
universal potness
potness in pot by inherence

no pot in ground by contact
no cloth in ground by contact
`,
    tryText: "Remove the line about potness. The language then makes the name itself.",
    hint: "Delete line 3, <code>potness in pot by inherence</code>. There is no error. In the picture for the pot, look for the name made from the word pot and an ending.",
    tryFind: "potness in pot by inherence\n",
    tryReplace: "",
    expectPicture: "by pot-ness",
  },
  {
    id: 31,
    title: "Properties that come in pairs",
    source: "Text 31, pp. 94-95",
    text: `
      <p>A property that comes to a thing through something else always has a partner, and the two
      describe each other. You have met these pairs:</p>
      <ul>
        <li>locatedness and locusness</li>
        <li>contentness and containerness</li>
        <li>causeness and effectness</li>
        <li>counter-positiveness and base-relatumness</li>
      </ul>
      <p>In a picture, the two-headed arrow joins the partners.</p>
      <p>The absence itself also describes the counter-positiveness. So does the delimitorness in
      potness, and there the describing goes both ways.</p>`,
    code: `substance pot, stick, ground
universal potness, stickness
potness in pot by inherence
stickness in stick by inherence
pot in ground by contact

causation "a stick makes a pot":
    cause: stick
    effect: pot

no stick in ground by contact

cognition "the ground is the locus of the pot":
    qualificand: ground
    qualifier: locusness described by locatedness in pot
    relation: self_linking
`,
    tryText: "Pair locusness with another locusness.",
    hint: "On line 15, change <code>locatedness</code> to <code>locusness</code>. Properties come in pairs, such as cause and effect. Ask what locusness is paired with.",
    tryFind: "described by locatedness in",
    tryReplace: "described by locusness in",
    expectRule: "R20",
    noFix: true,
  },
  {
    id: 32,
    title: "The absence of an absence",
    source: "Text 32, pp. 96-97",
    text: `
      <p>If the absence of a pot is itself absent from the ground, then the pot is there. So the
      absence of the absence of a pot is the pot. A third absence is the same as the first.</p>
      <p>The absence of a pot is then opposed to two things, the pot and the absence of that
      absence. So one absence can have more than one counter-positive.</p>
      <p>Not everyone accepts this. Some say that something positive and something negative cannot
      be the same.</p>`,
    code: `substance pot, ground
universal potness
potness in pot by inherence

pot in ground by contact
no absence of pot in ground by self_linking
`,
    tryText: "Add a third absence.",
    hint: "On line 6, write <code>absence of</code> once more, so that it reads <code>no absence of absence of pot</code>. There is no error. The picture says which simpler absence this equals.",
    tryFind: "no absence of pot",
    tryReplace: "no absence of absence of pot",
    expectPicture: "the same as absence of pot",
  },
  {
    id: 33,
    title: "In the whole of it, or in a part",
    source: "Text 33, pp. 98-99",
    text: `
      <p>Some things are in the whole of their locus. A universal is, and so is the absence of
      colour in ether. Others are only in a part of it. A monkey sits on a branch of the tree, so
      its contact with the tree does not reach the root.</p>
      <p>Write <code>at</code> to say where a partial thing holds. State the parts of the tree
      with <code>has</code>.</p>`,
    code: `substance monkey, branch, root
substance tree has branch, root
universal treeness
treeness in tree by inherence

monkey in tree by contact at branch
no monkey in tree by contact at root
`,
    tryText: "Say that treeness is only in a branch.",
    hint: "On line 4, add <code>at branch</code> at the end. Lines 6 and 7 limit contact to a part, because contact can be in one part only. Can a tree be a tree only in its branch?",
    tryFind: "treeness in tree by inherence",
    tryReplace: "treeness in tree by inherence at branch",
    expectRule: "R22",
    noFix: true,
  },
  {
    id: 34,
    title: "A part, a time or a region",
    source: "Text 34, pp. 99-102",
    text: `
      <p>What is partly in its locus has something that limits it.</p>
      <ul>
        <li>A part of the locus, such as a branch.</li>
        <li>A time. At the moment a flower comes to be, it has no fragrance yet.</li>
        <li>A region. In spring there is barley in Magadha and none on the mountain.</li>
      </ul>
      <p>If the locus is in space, a part or a time limits it. If the locus is a time, a region
      does.</p>`,
    code: `substance flower, barley, magadha, mountain
quality fragrance
time first_moment, later, spring

no fragrance in flower by inherence at first_moment
fragrance in flower by inherence at later

barley in spring by temporal at magadha
no barley in spring by temporal at mountain
`,
    tryText: "Limit what is in spring by another time.",
    hint: "On line 8, change <code>magadha</code> to <code>later</code>. Spring is already a time, so look at what kind of thing line 9 uses to limit it.",
    tryFind: "barley in spring by temporal at magadha",
    tryReplace: "barley in spring by temporal at later",
    expectRule: "R22",
    noFix: true,
  },
  {
    id: 35,
    title: "Sharing a locus with one’s own absence",
    source: "Text 35, pp. 103-104",
    text: `
      <p>In Sanskrit the word for the limiting part is usually in the locative case: on the branch, at the
      root. In this language it follows <code>at</code>.</p>
      <p>A partial absence shares its locus with the thing that is absent. The monkey and its
      absence are both in the tree. An absence that fills its whole locus never does this.</p>`,
    code: `substance monkey, branch, root
substance tree has branch, root

monkey in tree by contact at branch
no monkey in tree by contact at root
`,
    tryText: "Put the monkey and its absence at the same place.",
    hint: "On line 5, change <code>root</code> to <code>branch</code>. Then compare it with the line above. The monkey and its absence can share a tree only at different places.",
    tryFind: "at root",
    tryReplace: "at branch",
    expectRule: "R21",
    noFix: true,
  },
  {
    id: 36,
    title: "A pot is not a cloth",
    source: "Text 36, pp. 105-106",
    text: `
      <p>“A pot is not a cloth” states an absence too. What is absent from the pot is being
      identical with a cloth. This is <em>mutual absence</em> (<em>anyonyābhāva</em>), and it is
      the same as difference.</p>
      <p>Every other absence is a <em>relational absence</em> (<em>saṃsargābhāva</em>), such as
      “there is no pot on the ground”.</p>
      <p>Write identity as <code>is</code> and difference as <code>is not</code>.</p>`,
    code: `substance pot, cloth, ground
quality blue
universal potness, clothness
potness in pot by inherence
clothness in cloth by inherence

pot is not cloth
no pot in ground by contact
`,
    tryText: "Say that the pot is its blue colour.",
    hint: "On line 7, write <code>pot is blue</code>. The word <code>is</code> says that two things are one and the same. To say the pot has a colour you would use <code>in</code>.",
    tryFind: "pot is not cloth",
    tryReplace: "pot is blue",
    expectRule: "R24",
  },
  {
    id: 37,
    title: "No pot in the pot",
    source: "Text 37, pp. 107-108",
    text: `
      <p>The form of a sentence shows which absence it states. “A pot is not a cloth” names both
      things in the same case, so it states a difference. “There is no pot on the ground” puts
      the ground in the locative, so it states a relational absence.</p>
      <p>This matters even with one thing. “There is no pot in the pot” is true. “The pot is not
      the pot” is false, because everything is identical with itself and with nothing else.</p>`,
    code: `substance pot
universal potness
potness in pot by inherence

no pot in pot by contact
pot is pot
`,
    tryText: "Say that the pot is not the pot.",
    hint: "On line 6, put <code>not</code> after <code>is</code>. Line 5 denies that the pot is located in itself, which is fine. Your line denies that the pot is itself.",
    tryFind: "pot is pot",
    tryReplace: "pot is not pot",
    expectRule: "R24",
    noFix: true,
  },
  {
    id: 38,
    title: "Delimitors are everywhere",
    source: "Text 38, p. 109",
    text: `
      <p>So far you have mostly looked for the delimitor of an absent thing. Every acquired
      property has one: being a cause, being an effect, being a qualifier, being what is proved.
      The thing’s own property limits it, and so does a relation. Lesson 40 shows which properties
      no relation limits.</p>
      <p>Below, one stick is a cause, and it is also absent from the ground. Stickness limits both
      properties.</p>`,
    code: `substance stick, pot, ground
universal stickness, potness
stickness in stick by inherence
potness in pot by inherence

causation "a stick makes a pot":
    cause: stick by contact
    effect: pot by inherence

no stick in ground by contact
`,
    tryText: "Make the pot the cause and the stick the effect.",
    hint: "Swap <code>stick</code> and <code>pot</code> on line 7 and the line below it, and leave the relations where they are. There is no error. The picture now speaks of the causeness in the pot.",
    tryFind: "cause: stick by contact\n    effect: pot by inherence",
    tryReplace: "cause: pot by contact\n    effect: stick by inherence",
    expectPicture: "The causeness in pot",
  },
  {
    id: 39,
    title: "The delimitor of a delimitor",
    source: "Text 39, pp. 109-112",
    text: `
      <p>“There is no man with a stick.” What is absent is a man, in the form of having a stick.
      The stick limits his counter-positiveness.</p>
      <p>The stick is then a delimitor, and being a delimitor is an acquired property as well.
      Stickness limits it. There the chain stops, because stickness appears here simply as
      itself.</p>
      <p>Relations limit these too. The stick is with the man by contact, and stickness is in the
      stick by inherence. Read the picture from the bottom up.</p>`,
    code: `substance man, stick, house
universal manhood, stickness
manhood in man by inherence
stickness in stick by inherence
stick in man by contact

no man as stick in house by contact
`,
    tryText: "Deny any man at all. The chain becomes one step.",
    hint: "On line 7, delete <code>as stick</code>. There is no error. Before, the man was limited by the stick and the stick by stickness. See what limits the man now.",
    tryFind: "no man as stick in",
    tryReplace: "no man in",
    expectPicture: "in man is delimited by manhood",
  },
  {
    id: 40,
    title: "Where the relation limits, and where it does not",
    source: "Text 40, pp. 112-113",
    text: `
      <p>In “the mountain has fire”, the relation of contact limits the fire’s side: fire is
      claimed there by contact and in no other way.</p>
      <p>The mountain’s side is limited by mountainhood only. A property of the thing that
      possesses, such as locusness or qualificandness, is limited by no relation.</p>
      <p>In the picture, look for the relation beside each double arrow. One side has none.</p>`,
    code: `substance mountain, fire
universal mountainhood, fireness
mountainhood in mountain by inherence
fireness in fire by inherence
fire in mountain by contact

cognition "the mountain has fire":
    qualificand: mountain as mountainhood
    qualifier: fire as fireness
    relation: contact
`,
    tryText: "Claim the fire by self-linking.",
    hint: "On line 10, change <code>contact</code> to <code>self_linking</code>. Fire and mountain are both substances. Line 5 shows how one of them is in the other.",
    tryFind: "relation: contact",
    tryReplace: "relation: self_linking",
    expectRule: "R10",
    noFix: true,
  },
  {
    id: 41,
    title: "Fire on the mountain",
    source: "Text 41, pp. 114-115",
    text: `
      <p>“The mountain has fire, because it has smoke.” An inference has three parts.</p>
      <ul>
        <li>The <em>subject</em> (<em>pakṣa</em>): the mountain.</li>
        <li>The <em>probandum</em> (<em>sādhya</em>), which is to be proved: fire.</li>
        <li>The <em>reason</em> or probans (<em>hetu</em>): smoke.</li>
      </ul>
      <p>Each part gets a property, and its own universal limits that property. Mountainhood
      limits being the subject, fireness limits being the probandum, and smokeness limits being
      the reason. Contact limits the last two as well.</p>
      <p>The reason says that the mountain has smoke, so this language asks you to state that
      first. It does not check that fire is wherever smoke is.</p>`,
    code: `substance mountain, fire, smoke
universal mountainhood, fireness, smokeness
mountainhood in mountain by inherence
fireness in fire by inherence
smokeness in smoke by inherence

smoke in mountain by contact

inference "fire on the mountain":
    subject: mountain
    probandum: fire by contact
    reason: smoke by contact
`,
    tryText: "Remove the line that puts smoke on the mountain.",
    hint: "Delete line 7, <code>smoke in mountain by contact</code>. Smoke is the reason for the inference, so ask what happens when it is not on the mountain.",
    tryFind: "smoke in mountain by contact\n",
    tryReplace: "",
    expectRule: "R25",
  },
  {
    id: 42,
    title: "When the delimitor can be divided",
    source: "Text 42, pp. 115-116",
    text: `
      <p>“The old man will die, because he is human.” What is to be proved is death, and deathhood
      limits it.</p>
      <p>Death is the stopping of breath, so deathhood has parts, and here it is
      <code>divisible</code>. The delimitorness in a divisible property has a delimitor of its
      own, here deathhood-ness. With an indivisible delimitor the chain would stop one step
      earlier.</p>`,
    code: `substance old_man
quality death, breath, ending
universal humanness
humanness in old_man by inherence
divisible deathhood has breath, ending
deathhood in death by self_linking

inference "the old man will die":
    subject: old_man
    probandum: death as deathhood by inherence
    reason: humanness by inherence
`,
    tryText: "Remove the line that puts deathhood in death.",
    hint: "Delete line 6, <code>deathhood in death by self_linking</code>. The probandum is death known as deathhood, and nothing now says that death has it.",
    tryFind: "deathhood in death by self_linking\n",
    tryReplace: "",
    expectRule: "R6",
  },
  {
    id: 43,
    title: "Another use of the word",
    source: "Text 43, pp. 116-117",
    text: `
      <p>Sometimes <em>avacchedaka</em> means no more than “qualifier”, and <em>avacchinna</em> no
      more than “qualified by”, or “locus of”. “Whatever is delimited by fireness” then means the
      locus of fireness, which is any fire. In the same way, a “stick-delimited man” is a man who
      has a stick.</p>
      <p>In this language, both uses are written with <code>as</code>. The man below is known
      through his stick.</p>`,
    code: `substance man, stick, house
universal manhood, stickness
manhood in man by inherence
stickness in stick by inherence
stick in man by contact
man in house by contact

cognition "a man with a stick is in the house":
    qualificand: house
    qualifier: man as stick as stickness
    relation: contact
`,
    tryText: "Remove the line that gives the man a stick.",
    hint: "Delete line 5, <code>stick in man by contact</code>. The cognition still speaks of the man as one with a stick.",
    tryFind: "stick in man by contact\n",
    tryReplace: "",
    expectRule: "R6",
  },
  {
    id: 44,
    title: "Before words",
    source: "Text 44, pp. 118-120",
    text: `
      <p>In the first moment of seeing, a thing and its property both appear, but not the relation
      between them. This is <em>non-qualified</em> cognition (<em>nirvikalpaka</em>). Nothing in
      it qualifies anything, so it cannot be put into words.</p>
      <p>Write it with <code>relation: none</code>. The picture has two boxes and no line between
      them.</p>`,
    code: `substance pot
universal potness
potness in pot by inherence

cognition "first sight":
    qualificand: pot
    qualifier: potness
    relation: none
`,
    tryText: "Say that the pot is already known through potness.",
    hint: "On line 6, add <code>as potness</code> at the end. Then look at <code>relation: none</code>. At first sight nothing is yet known through anything else.",
    tryFind: "qualificand: pot\n",
    tryReplace: "qualificand: pot as potness\n",
    expectRule: "R26",
  },
  {
    id: 45,
    title: "First the qualifier, then the qualified",
    source: "Text 45, pp. 120-122",
    text: `
      <p>Someone who does not know what white is cannot know that a cloth is white. The qualifier
      has to be known before the thing can be known through it.</p>
      <p>So first sight comes first, and the qualified cognition follows. Use <code>after</code>
      to name the cognition that another one arises from.</p>
      <p>Then, at once or some time later, you may become aware that you know this. That is
      <em>awareness</em> of a cognition (<em>anuvyavasāya</em>). Write <code>awareness</code>,
      and name the cognition it is <code>of</code>. All three are in the self by inherence.</p>`,
    code: `substance cloth
quality white
universal whiteness, clothness
whiteness in white by inherence
clothness in cloth by inherence
white in cloth by inherence

cognition "first sight":
    qualificand: cloth
    qualifier: white
    relation: none

cognition "the cloth is white":
    qualificand: cloth
    qualifier: white as whiteness
    relation: inherence
    after: "first sight"

awareness "I know that the cloth is white":
    of: "the cloth is white"
`,
    tryText: "Leave white out of the first sight.",
    hint: "On line 10, change <code>white</code> to <code>clothness</code>. The second cognition uses white as its qualifier, so ask where white was seen first.",
    tryFind: "qualifier: white\n",
    tryReplace: "qualifier: clothness\n",
    expectRule: "R27",
    noFix: true,
  },
  {
    id: 46,
    title: "The qualified of the qualified",
    source: "Text 46, pp. 122-124",
    text: `
      <p>“There are black cattle in the shed.” This takes three steps. First, cattle and black
      appear without a relation. Next, you see that the cattle are black. Only then can black
      cattle qualify the shed.</p>
      <p>The last step is a cognition of what is qualified by something that is itself
      qualified.</p>`,
    code: `substance cattle, shed
quality black
universal blackness
blackness in black by inherence
black in cattle by inherence
cattle in shed by contact

cognition "first":
    qualificand: cattle
    qualifier: black
    relation: none

cognition "second":
    qualificand: cattle
    qualifier: black as blackness
    relation: inherence
    after: "first"

cognition "third":
    qualificand: shed
    qualifier: cattle as black
    relation: contact
    after: "second"
`,
    tryText: "Go to the third step straight from the first.",
    hint: "On line 23, change <code>second</code> to <code>first</code>. The third cognition speaks of black cattle. Find the step in which the cattle are known as black.",
    tryFind: "after: \"second\"",
    tryReplace: "after: \"first\"",
    expectRule: "R27",
    noFix: true,
  },
  {
    id: 47,
    title: "Several delimitors at once",
    source: "Text 47, pp. 125-127",
    text: `
      <p>The qualificand is the subject of the sentence and the qualifier is its predicate.
      Whatever further qualifies either one is a delimitor.</p>
      <p>In “the muddy hill is beautiful”, both mud and hillness limit the hill’s qualificandness.
      Join them with a comma after <code>as</code>. The book’s own example is longer: a hill made
      of mud, rich in beautiful flowers in the month of Āśvina.</p>`,
    code: `substance hill, mud
quality beauty
universal hillness, beautyhood
hillness in hill by inherence
beautyhood in beauty by inherence
mud in hill by contact
beauty in hill by inherence

cognition "the muddy hill is beautiful":
    qualificand: hill as mud, hillness
    qualifier: beauty as beautyhood
    relation: inherence
`,
    tryText: "Speak of the hill only as a hill.",
    hint: "On line 10, delete <code>mud,</code> and keep <code>hill as hillness</code>. There is no error. In the picture, count what limits the hill before and after.",
    tryFind: "hill as mud, hillness",
    tryReplace: "hill as hillness",
    expectPicture: "in hill is delimited by hillness, and is described by the qualifierness in beauty",
  },
  {
    id: 48,
    title: "Qualifier and qualificand describe each other",
    source: "Text 48, pp. 127-128",
    text: `
      <p>Qualifierness and qualificandness are partners, like locatedness and locusness. The one
      in potness is described by the one in the pot, and the other way round.</p>
      <p>As in Text 24, there is a short form, “described by the pot”, and a full form, “described
      by the qualificandness in the pot”. The analysis under the picture uses the full form.</p>`,
    code: `substance pot
quality blue
universal potness, blueness
potness in pot by inherence
blueness in blue by inherence
blue in pot by inherence

cognition "the pot is blue":
    qualificand: pot as potness
    qualifier: blue as blueness
    relation: inherence
`,
    tryText: "Make potness the qualifier.",
    hint: "Change line 9 to <code>qualificand: pot as blue</code> and the line below it to <code>qualifier: potness</code>. There is no error. In the picture, the two roles describe each other again, now with potness.",
    tryFind: "pot as potness\n    qualifier: blue as blueness",
    tryReplace: "pot as blue\n    qualifier: potness",
    expectPicture: "described by the qualifierness in potness",
  },
  {
    id: 49,
    title: "What is known and what is new",
    source: "Text 49, pp. 128-129",
    text: `
      <p>“Rāma, who is devoted to his father, is to be honoured.” His devotion is already known,
      and it tells you which Rāma is meant. That he is to be honoured is what the sentence
      adds.</p>
      <p>Write what is known after <code>as</code>, and what is new as the qualifier.</p>`,
    code: `substance rama
quality devotion, honour
universal devotionness, honourness
devotionness in devotion by inherence
honourness in honour by inherence
devotion in rama by inherence
honour in rama by inherence

cognition "devoted Rama is to be honoured":
    qualificand: rama as devotion
    qualifier: honour as honourness
    relation: inherence
`,
    tryText: "Say again what is already known.",
    hint: "On line 11, write <code>qualifier: devotion as devotionness</code>. The line above already speaks of Rama as devoted, so ask what this cognition adds.",
    tryFind: "qualifier: honour as honourness",
    tryReplace: "qualifier: devotion as devotionness",
    expectRule: "R28",
    noFix: true,
  },
  {
    id: 50,
    title: "Of some, or of every one",
    source: "Text 50, pp. 129-131",
    text: `
      <p>“A brahmin is learned” is true of some. “A man is mortal” is true of every man. The words
      look alike, but in the second one mortality is wherever manhood is.</p>
      <p>Write <code>some</code> or <code>every</code> before the qualificand. The language
      rejects <code>every</code> if the program itself states an exception.</p>`,
    code: `substance man, devadatta
quality learning
universal manhood, mortality, learningness
manhood in man by inherence
manhood in devadatta by inherence
mortality in man by inherence
learningness in learning by inherence
learning in man by inherence
no learning in devadatta by inherence

cognition "every man is mortal":
    qualificand: every man
    qualifier: mortality
    relation: inherence

cognition "some man is learned":
    qualificand: some man
    qualifier: learning as learningness
    relation: inherence
`,
    tryText: "Say that every man is learned.",
    hint: "On line 17, change <code>some</code> to <code>every</code>. Then look at line 10. It takes one person without learning to make this false.",
    tryFind: "qualificand: some man",
    tryReplace: "qualificand: every man",
    expectRule: "R29",
  },
  {
    id: 51,
    title: "The main qualifier",
    source: "Text 51, pp. 131-132",
    text: `
      <p>“The blue pot is on the ground” has more than one qualifier. Blue qualifies the pot, and
      the blue pot qualifies the ground. The one that is predicated is the main qualifier, and
      what it qualifies is the main qualificand.</p>
      <p>Below, honour is the main qualifier of Rāma. His devotion is a lesser one, so the picture
      draws that pair separately and paler.</p>`,
    code: `substance rama
quality devotion, honour
universal devotionness, honourness
devotionness in devotion by inherence
honourness in honour by inherence
devotion in rama by inherence
honour in rama by inherence

cognition "devoted Rama is honoured":
    qualificand: rama as devotion as devotionness
    qualifier: honour as honourness
    relation: inherence
`,
    tryText: "Exchange the main qualifier and the lesser one.",
    hint: "Exchange the two qualities: line 10 becomes <code>qualificand: rama as honour as honourness</code>, and the line below it <code>qualifier: devotion as devotionness</code>. There is no error. See which quality the picture now treats as already known.",
    tryFind: "rama as devotion as devotionness\n    qualifier: honour as honourness",
    tryReplace: "rama as honour as honourness\n    qualifier: devotion as devotionness",
    expectPicture: "The qualificandness in rama is delimited by honour",
  },
  {
    id: 52,
    title: "A post or a man?",
    source: "Text 52, pp. 132-134",
    text: `
      <p>At dusk you see something tall. Is it a post or a man? In a doubt (<em>saṃśaya</em>), one
      thing has opposed qualifiers. A thing and its absence are the plainest example.</p>
      <p>Join the sides with <code>or</code>. “A post or a man” has four sides: being a post and
      its absence, and being a man and its absence. Some count only two.</p>
      <p>A cognition without a doubt is <em>determinate</em> (<em>niścaya</em>).</p>
      <p>One cognition can also be of several things (<em>samūhālambana</em>), each with its own
      qualifier. Write <code>and</code> on a line of its own between them. Each thing then has a
      qualificandness of its own. In a doubt there is only one.</p>`,
    code: `substance this, post, man
universal manhood, posthood
posthood in post by inherence
manhood in man by inherence

cognition "is it a man?":
    qualificand: this
    qualifier: manhood or absence of manhood
    relation: inherence

cognition "is it a post or a man?":
    qualificand: this
    qualifier: posthood or manhood
    relation: inherence

cognition "a post and a man":
    qualificand: post
    qualifier: posthood
    relation: inherence
    and
    qualificand: man
    qualifier: manhood
    relation: inherence
`,
    tryText: "Put the same thing on both sides.",
    hint: "On line 13, change <code>posthood</code> to <code>manhood</code>. A doubt wavers between two sides. Count how many different sides are left.",
    tryFind: "posthood or manhood",
    tryReplace: "manhood or manhood",
    expectRule: "R30",
    noFix: true,
  },
  {
    id: 53,
    title: "More likely than not",
    source: "Text 53, pp. 134-135",
    text: `
      <p>The two sides of a doubt can be equal, or one can have more in its favour. In the rainy
      month of Bhādrapada, you wonder whether it will rain, and you lean towards rain. This kind
      of doubt is called <em>possibility</em> (<em>sambhāvanā</em>).</p>
      <p>Name the side you lean towards with <code>stronger</code>.</p>`,
    code: `substance rain, field
universal rainness
rainness in rain by inherence

cognition "it will probably rain":
    qualificand: field
    qualifier: rain or absence of rain
    relation: contact
    stronger: rain
`,
    tryText: "Lean towards something that is not a side of the doubt.",
    hint: "On line 9, change <code>rain</code> to <code>rainness</code>. Then read the two sides of the doubt, which stand on either side of <code>or</code>. A doubt can lean only towards one of them.",
    tryFind: "stronger: rain",
    tryReplace: "stronger: rainness",
    expectRule: "R30",
    noFix: true,
  },
];

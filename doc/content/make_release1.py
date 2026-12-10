# Generates release1-batch.json (Step 10.2). Original sentences only; every question is imported as a draft.
# Correct option is listed first here; positions are then balanced deterministically.
import json, random

Q = {
"Tenses": [
 ("Daily life","My brother ____ tennis every Saturday morning.","plays|play|is playing|played","Habit: present simple. With 'my brother' (he) the verb takes -s."),
 ("Park","Look! The children ____ in the park now.","are playing|play|played|plays","'Look!' and 'now' show an action happening at this moment: present continuous."),
 ("Evening","When I called her last night, she ____ dinner.","was cooking|cooks|has cooked|will cook","An action in progress at a moment in the past: past continuous."),
 ("Weather","I think it ____ tomorrow, so take an umbrella.","will rain|rains|rained|has rained","'I think' + a prediction about the future: will + base form."),
 ("Holiday","We ____ to the beach last summer.","went|go|have gone|are going","'Last summer' is a finished past time: past simple."),
 ("Travel","The train ____ at 7:30 tomorrow morning, so we must hurry.","leaves|left|has left|was leaving","A fixed timetable can use the present simple for the future."),
],
"Present perfect": [
 ("Hometown","She ____ lived in this town since she was a child.","has|is|did|was","'Since' + a starting point: present perfect (has + past participle)."),
 ("Food","I have never ____ sushi before.","eaten|eat|ate|eating","have/has + past participle. The participle of 'eat' is 'eaten'."),
 ("Friends","How long ____ you known your best friend?","have|did|are|do","'How long' asks about a period up to now: present perfect."),
 ("Morning","My father ____ just left for work, so he isn't here now.","has|have|is|was","'Just' and a result now: has + past participle."),
 ("Homework","They ____ their homework yet.","haven't finished|don't finish|didn't finished|hasn't finished","'Yet' in a negative sentence goes with the present perfect. 'They' takes 'have'."),
 ("Lost things","I lost my key last week, and I still ____ it.","haven't found|didn't find|don't found|won't found","'Still' + a result that continues now: present perfect negative."),
],
"Passive voice": [
 ("Travel","This old temple ____ by thousands of visitors every year.","is visited|visit|visits|is visiting","The temple receives the action: is/are + past participle."),
 ("Night","The window ____ by someone during the night.","was broken|broke|has broke|breaking","Past passive: was/were + past participle."),
 ("Languages","English ____ in many countries around the world.","is spoken|speaks|is speaking|spoke","English receives the action of speaking: is + spoken."),
 ("Construction","The new bridge will ____ next spring.","be finished|finish|finished|be finishing","Future passive: will be + past participle."),
 ("Bicycle","My bicycle ____ stolen yesterday, so I went to school by bus.","was|is|were|has","'Yesterday' + singular subject: was + past participle."),
 ("School","The homework must ____ by tomorrow.","be handed in|hand in|handing in|handed in","Modal passive: must be + past participle."),
],
"Infinitives": [
 ("Future","I want ____ a doctor in the future.","to be|be|being|been","'Want' is followed by to + base form."),
 ("Exercise","She was too tired ____ any more.","to walk|walking|walk|walked","too + adjective + to + base form."),
 ("Sleep","It is important ____ enough sleep before an exam.","to get|get|getting|got","It is + adjective + to + base form."),
 ("Home","My mother told me ____ the door when I left.","to lock|lock|locking|locked","'Tell someone' is followed by to + base form."),
 ("Weekend","We decided not ____ a picnic because of the rain.","to have|have|having|to having","The negative infinitive is 'not to + base form'."),
 ("Machines","Do you know how ____ this machine?","to use|use|using|used","'How' + to + base form."),
],
"Gerunds": [
 ("Hobbies","She enjoys ____ pictures of flowers.","taking|take|to take|taken","'Enjoy' is followed by a gerund (-ing)."),
 ("Thanks","Thank you for ____ me with my homework.","helping|help|to help|helped","After a preposition ('for') use a gerund."),
 ("Music","My brother is good at ____ the guitar.","playing|play|to play|played","'Good at' is followed by a gerund."),
 ("Plans","I'm looking forward to ____ you next week.","seeing|see|saw|seen","In 'look forward to', 'to' is a preposition, so use a gerund."),
 ("Sports","He gave up ____ in the afternoon when it started to rain heavily.","running|run|to run|ran","'Give up' is followed by a gerund."),
 ("Health food","____ vegetables every day is good for your body.","Eating|Eat|To eaten|Ate","A gerund can be the subject of a sentence."),
],
"Relative clauses": [
 ("Family","The girl ____ is standing by the door is my cousin.","who|which|whose|where","'Who' is the subject relative pronoun for a person."),
 ("Shopping","This is the book ____ I bought yesterday.","which|who|whose|where","'Which' refers to a thing."),
 ("Jobs","I have a friend ____ father is a pilot.","whose|who|which|whom","'Whose' shows possession: the friend's father."),
 ("Hometown","That is the town ____ my grandparents were born.","where|which|who|when","'Where' refers to a place."),
 ("Movies","The movie ____ we watched last night was very exciting.","that|who|where|whose","'That' can refer to a thing."),
 ("Week","Monday is the day ____ I am the busiest.","when|where|which|who","'When' refers to a time."),
],
"Conditionals": [
 ("Dreams","If I ____ more time, I would travel around the world.","had|have|will have|would have","Unreal present: if + past simple, would + base form."),
 ("Weather","If it ____ tomorrow, we will stay at home.","rains|rained|will rain|would rain","Real condition: if + present simple, will + base form."),
 ("Exam","If she had studied harder, she ____ the exam.","would have passed|would pass|will pass|passed","Unreal past: if + past perfect, would have + past participle."),
 ("Wishes","I wish I ____ a bigger room.","had|have|will have|would have","'I wish' + past simple expresses a present wish."),
 ("Advice","If I were you, I ____ that offer.","would accept|accept|will accept|accepted","'If I were you' + would + base form gives advice."),
 ("Time","You will be late ____ you leave now.","unless|if|because|although","'Unless' means 'if not': you will be late if you do not leave now."),
],
"Comparatives and superlatives": [
 ("Bags","This bag is ____ than that one.","heavier|heavy|heaviest|more heavy","Short adjective + -er + than. Heavy becomes heavier."),
 ("Class","She is the ____ student in our class.","tallest|tall|taller|most tall","'The' + superlative. Tall becomes tallest."),
 ("Tests","This question is ____ difficult than the last one.","more|much|most|very","Long adjective: more + adjective + than."),
 ("Running","My sister can run as ____ as I can.","fast|faster|fastest|more fast","as + adjective + as uses the base form."),
 ("Seasons","Winter is the ____ season for skiing.","best|good|better|well","'The' + superlative. Good becomes best."),
 ("Music","Playing the piano is ____ than I thought.","more difficult|difficulter|most difficult|so difficult","Long adjective: more + adjective + than."),
],
"Modal verbs": [
 ("School rules","You ____ wear a uniform at our school. It's a rule.","must|may|can|would","'Must' expresses a rule or strong duty."),
 ("Requests","____ you help me carry this box, please?","Could|Must|Shall|May","'Could you ...?' is a polite request."),
 ("Childhood","She ____ speak three languages when she was ten.","could|can|must|may","Past ability: could + base form."),
 ("Trips","I ____ to get up early tomorrow for the trip.","have|must|should|can","'Have to' expresses necessity. 'Must to' is not used."),
 ("Suggestions","____ we go to the museum together? - Yes, let's.","Shall|Will|Must|May","'Shall we ...?' makes a suggestion."),
 ("Plans","I'm afraid I ____ come to your party. I have another plan.","can't|mustn't|shouldn't|wouldn't","'Can't' says it is not possible for me to come."),
],
"Reported speech": [
 ("Feelings","She said that she ____ tired.","was|is|be|being","Reported speech moves the tense back: 'I am' becomes 'she was'."),
 ("School","My teacher asked me ____ I had finished my report.","if|that|what|which","A yes/no question is reported with 'if' or 'whether'."),
 ("Plans","He told me that he ____ go the next day.","would|will|has|did","'Will' becomes 'would' in reported speech."),
 ("Rules","He told me ____ late again.","not to be|don't be|not be|no be","A negative command is reported with tell + someone + not to + base form."),
 ("Promise","My brother promised that he ____ clean the room the next day.","would|will|can|shall","'Will' becomes 'would' in reported speech."),
 ("Class","The teacher told us ____ quiet during the test.","to be|be|being|been","A command is reported with tell + someone + to + base form."),
 ("Work","He said that he ____ already finished the work when I arrived.","had|has|have|was","Finished before a past moment: past perfect (had + past participle)."),
],
"Participles": [
 ("Bench","The boy ____ on the bench is my brother.","sitting|sit|sat|sits","A present participle (-ing) describes an action in progress."),
 ("Movies","I was ____ by the long movie.","bored|bore|boring|bores","Use -ed for the person who feels it (bored)."),
 ("Kitchen","The ____ glass was lying on the floor.","broken|break|breaking|broke","A past participle describes a thing that has had an action done to it."),
 ("Books","The story was so ____ that I couldn't stop reading.","exciting|excite|excited|excites","Use -ing for the thing that causes the feeling (exciting)."),
 ("Languages","English is a language ____ in many countries.","spoken|speak|spoke|speaking","'Spoken' (past participle) means 'that is spoken'."),
 ("News","She was ____ when she heard the good news.","surprised|surprise|surprising|surprises","Use -ed for the person who feels it (surprised)."),
],
"Prepositions": [
 ("Dates","My birthday is ____ April 5th.","on|in|at|by","Use 'on' with a specific date."),
 ("Morning","I usually get up ____ six o'clock.","at|in|on|to","Use 'at' with a clock time."),
 ("Home","I have lived here ____ 2015.","since|for|from|during","'Since' + a starting point in time."),
 ("Study","She is interested ____ science and history.","in|at|on|with","The phrase is 'interested in'."),
 ("Deadlines","Please finish this report ____ Monday. It's due then.","by|until|since|in","'By' means 'no later than' a deadline."),
 ("Pets","The cat jumped ____ the table and ate my fish.","onto|into|between|among","'Onto' shows movement to the top of a surface."),
],
}

rng = random.Random(20261211)
questions = []
n = 0
for topic, items in Q.items():
    slug = topic.lower().replace(" ", "-")
    t = 2 * list(Q).index(topic)
    targets = [(k + t) % 4 for k in range(len(items))]
    rng.shuffle(targets)
    # make sure each topic uses at least 3 different positions
    for i, (theme, stem, opts, expl) in enumerate(items):
        options = opts.split("|")
        assert len(options) == 4, stem
        correct, others = options[0], options[1:]
        pos = targets[i]
        shuffled = others[:]
        rng.shuffle(shuffled)
        shuffled.insert(pos, correct)
        questions.append({"id": f"r1-{slug}-{i+1}", "topic": topic, "theme": theme, "stem": stem,
                          "options": shuffled, "answer": pos, "explanation": expl})
        n += 1
doc = {"batch": "release1-core-2026-12", "level": "Eiken Pre-2", "status": "draft-needs-review", "questions": questions}
with open("release1-batch.json", "w", encoding="utf-8", newline="\n") as f:
    json.dump(doc, f, ensure_ascii=False, indent=2)
    f.write("\n")
print(n, "questions; answer positions:", [sum(1 for q in questions if q["answer"] == k) for k in range(4)])

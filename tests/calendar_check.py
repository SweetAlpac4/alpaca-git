"""Optional read-only comparison of GitHub profile cells and the authenticated GraphQL response."""
import json
from pathlib import Path
import re
import sys


def compare(graphql, profile):
    raw=json.loads(Path(graphql).read_text())["data"]["viewer"]["contributionsCollection"]
    cal=raw["contributionCalendar"]
    levels=["NONE","FIRST_QUARTILE","SECOND_QUARTILE","THIRD_QUARTILE","FOURTH_QUARTILE"]
    days={d["date"]:(d["contributionCount"],levels.index(d["contributionLevel"])) for w in cal["weeks"] for d in w["contributionDays"]}
    html=Path(profile).read_text()
    labels=dict(re.findall(r'<tool-tip [^>]*for="([^"]+)"[^>]*>(No|[\d,]+) contribution',html))
    public={day:(int(labels[key].replace("No","0").replace(",","")),int(level)) for day,key,level in
            re.findall(r'data-date="([^"]+)" id="([^"]+)" data-level="(\d)"',html) if key in labels}
    assert days and sum(n for n,l in days.values())==cal["totalContributions"]
    print(len(days),"GraphQL days,",len(public),"profile days,",sum(1 for k,v in days.items() if public.get(k)==v),"matching dates, counts and levels")
    assert days.keys()==public.keys(), "Different date ranges"
    print("GraphQL total",cal["totalContributions"],"profile total",sum(n for n,_ in public.values()))
    print("Different counts",sum(days[d][0]!=public[d][0] for d in days),"different levels",sum(days[d][1]!=public[d][1] for d in days))
    if "--strict" in sys.argv:
        assert days==public, "Visibility, dates or counts differ. Confirm profile visibility and snapshot time."


if __name__=="__main__":
    compare(*sys.argv[1:3])

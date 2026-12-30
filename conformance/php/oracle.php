<?php
use League\Period\{Period,Bounds,DatePoint,Duration,Sequence};

function evaluate(array $c): array
{
    [$zone,$epoch,$micro,$len,$offset,$width,$i,$j,$spec] = $c;
    $t = (new DateTimeImmutable('@'.$epoch))->setTimezone(new DateTimeZone($zone))->modify("+$micro microseconds");
    $at = fn($n) => $t->setTimestamp($epoch+$n)->modify("+$micro microseconds");
    $a = Period::fromDate($t,$at($len),Bounds::cases()[$i]);
    $b = Period::fromDate($at($offset),$at($offset+$width),Bounds::cases()[$j]);
    $d = Duration::fromIsoString($spec);
    $p = DatePoint::fromDate($t);
    $out = [$a,$b,$a->overlaps($b),$a->abuts($b),$a->meets($b),$a->isBefore($b),$a->contains($b),
        $a->isDuring($b),$a->isStartedBy($b),$a->isEndedBy($b),$a->merge($b),$a->union($b),
        $a->subtract($b),$a->timeDurationDiff($b),$a->durationCompare($d),$p->isoWeek(),$p->isoYear(),
        $p->quarter(),$p->semester(),$p->day(),$a->snapToMonth(),$a->expand($d),$a->toBourbaki('Y-m-d H:i:s.u')];
    if ($a->overlaps($b)) {
        $out[] = $a->intersect($b);
        $out[] = $a->diff($b);
    } else {
        $out[] = $a->gap($b);
    }
    return [$c,$out];
}

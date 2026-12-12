<<<<
            let slot = table.slots.entry(id.to_owned()).or_default();
            let refused = mutation && slot.publishing;
            let entry = match slot.holder {
                None if refused && !slot.lenders.is_empty() => return Err(Reentry),
                None => {
                    slot.holder = Some((me, 1));
                    Entry::First
                }
                Some((holder, _)) if holder == me => {
                    if refused {
                        return Err(Reentry);
                    }
                    if let Some((_, depth)) = slot.holder.as_mut() {
                        *depth += 1;
                    }
                    Entry::Nested
                }
====
            let slot = table.slots.entry(id.to_owned()).or_default();
            let refused = mutation && slot.publishing;
            let (holder, lent) = (slot.holder, !slot.lenders.is_empty());
            let entry = match holder {
                None if refused && lent => return Err(Reentry),
                None => {
                    table.slots.get_mut(id).expect("slot").holder = Some((me, 1));
                    Entry::First
                }
                Some((holder, _)) if holder == me => {
                    if refused {
                        return Err(Reentry);
                    }
                    if let Some((_, depth)) = table.slots.get_mut(id).expect("slot").holder.as_mut() {
                        *depth += 1;
                    }
                    Entry::Nested
                }
>>>>

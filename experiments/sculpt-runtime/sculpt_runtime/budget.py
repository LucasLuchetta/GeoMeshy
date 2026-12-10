"""Opt-in triangle budget and eye mesh resolution for recipe builds."""

def mesh_limits(recipe):
    subdivisions = recipe.get('eye_subdivisions', 4)
    budget = recipe.get('triangle_budget')
    if type(subdivisions) is not int or not 1 <= subdivisions <= 5:
        raise ValueError('eye_subdivisions must be an integer from 1 to 5')
    if budget is not None and (type(budget) is not int or budget <= 0):
        raise ValueError('triangle_budget must be a positive integer')
    return subdivisions, budget


def check_triangle_budget(parts, budget):
    total = sum(len(m.faces) for m in parts)
    if budget is not None and total > budget:
        raise ValueError(f'triangle budget exceeded: {total} > {budget}')
    return total

#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_merge(t_list **a, t_list *b);
int main(void){
    t_list *a = mk("a", 0);
    ft_list_merge(&a, 0);
    printf("%s %d\n", (char *)a->data, a->next == 0);
    fr(a);
    t_list *b = 0;
    t_list *c = mk("z", mk("y", 0));
    ft_list_merge(&b, c);
    printf("%s %s %d\n", (char *)b->data, (char *)b->next->data, b->next->next == 0);
    fr(b);
    return 0;
}
